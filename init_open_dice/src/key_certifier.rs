// Copyright (C) 2026 The Android Open Source Project
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use anyhow::Context;
use binder::Status;
use coset::{CborSerializable, CoseKey};
use diced_open_dice::Cdi;
use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IKeyCertifier::{
    BnKeyCertifier, BpKeyCertifier, IKeyCertifier,
};
use google_sdv_init_open_dice::binder;
use hwtrust::publickey::{EcKind, PublicKey, SignatureKind};
use sdv_dice::CertificateIssuer;
use vvmtruststore::SignerCertificateClaims;

pub(crate) struct KeyCertifier {
    issuer: CertificateIssuer,
}

impl binder::Interface for KeyCertifier {}

fn status_err(msg: String) -> Status {
    Status::new_service_specific_error_str(-1, Some(msg))
}

impl IKeyCertifier for KeyCertifier {
    fn certifySigningKey(&self, subject: &str, key_cbor: &[u8]) -> binder::Result<Vec<u8>> {
        let subject_public_key = CoseKey::from_slice(key_cbor)
            .map_err(|e| status_err(format!("Failed to deserialize CoseKey: {e}")))?;
        let subject_public_key = PublicKey::from_cose_key(&subject_public_key)
            .map_err(|e| status_err(format!("Invalid key type {e}")))?;

        if subject_public_key.kind() != SignatureKind::Ec(EcKind::P256)
            && subject_public_key.kind() != SignatureKind::Ec(EcKind::P384)
        {
            return Err(status_err(format!(
                "Unsupported key type: {:?}",
                subject_public_key.kind()
            )));
        }

        let cert = SignerCertificateClaims {
            issuer: self.issuer.name.clone(),
            subject: subject.to_owned(),
            subject_public_key,
        }
        .sign(&self.issuer.private_key)
        .map_err(|e| status_err(format!("Failed create certificate: {e}")))?;

        let cbor_bytes =
            cert.to_vec().map_err(|e| status_err(format!("Failed to serialize CoseSign1: {e}")))?;

        Ok(cbor_bytes)
    }
}

impl KeyCertifier {
    pub fn try_new(cdi_attest: &Cdi, android_dice_chain: &[u8]) -> anyhow::Result<Self> {
        let issuer = CertificateIssuer::from_dice_artifacts(cdi_attest, android_dice_chain)?;
        Ok(KeyCertifier { issuer })
    }

    pub fn move_service_to_binder(self) -> anyhow::Result<()> {
        let key_certifier_binder =
            BnKeyCertifier::new_binder(self, binder::BinderFeatures::default());
        let service_identifier =
            <BpKeyCertifier as IKeyCertifier>::get_descriptor().to_owned() + "/default";
        binder::add_service(&service_identifier, key_certifier_binder.as_binder())
            .with_context(|| format!("Failed to register {service_identifier}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coset::CoseSign1;
    use crypto_rpc::cert::{build_ec_private_key, public_from_private};
    use diced_open_dice::{bcc_handover_parse, Cdi, KeyAlgorithm};
    use hwtrust::{dice::Chain, publickey::PublicKey};
    use open_dice_driver::DiceArtifactsWithDiceChain;
    use openssl::pkey::{PKey, Private};
    use sample_dice_handover::{dice_artifacts_to_value, SdvDiceArtifactsBuilder};
    use sdv_dice::hwtrust_session;

    struct TestDiceArtifacts {
        cdi_attest: Cdi,
        dice_chain: Vec<u8>,
    }

    fn create_eddsa_key() -> CoseKey {
        use ciborium::Value;
        use coset::iana::{self, EnumI64};
        let label_crv = iana::OkpKeyParameter::Crv.to_i64();
        let label_x = iana::OkpKeyParameter::X.to_i64();
        coset::CoseKeyBuilder::new_okp_key()
            .param(label_crv, Value::from(iana::EllipticCurve::Ed25519.to_i64()))
            .param(label_x, Value::from(vec![0; 32]))
            .algorithm(iana::Algorithm::EdDSA)
            .add_key_op(iana::KeyOperation::Verify)
            .build()
    }

    fn create_ec_p_521_key() -> CoseKey {
        coset::CoseKeyBuilder::new_ec2_pub_key(
            coset::iana::EllipticCurve::P_521,
            vec![
                34, 113, 65, 21, 5, 175, 166, 212, 223, 238, 76, 85, 237, 149, 239, 4, 185, 13, 6,
                150, 232, 134, 135, 100, 118, 44, 8, 85, 34, 116, 78, 4,
            ],
            vec![
                131, 229, 50, 227, 235, 176, 238, 252, 199, 252, 244, 138, 23, 131, 178, 103, 174,
                240, 52, 176, 240, 130, 25, 36, 192, 180, 99, 37, 35, 169, 195, 147,
            ],
        )
        .build()
    }

    fn create_ec_public_key() -> anyhow::Result<PublicKey> {
        let subject_private_key: PKey<Private> = build_ec_private_key()?.try_into()?;
        public_from_private(&subject_private_key)?
            .try_into()
            .context("Failed to convert to PublicKey")
    }

    fn generate_dice_handover_cbor(key_algorithm: KeyAlgorithm) -> anyhow::Result<Vec<u8>> {
        let dice_artifacts = SdvDiceArtifactsBuilder::new_with_sample_values()
            .with_key_algorithm(key_algorithm)
            .build()?;
        Ok(dice_artifacts_to_value(dice_artifacts)?.to_vec()?)
    }

    fn create_dice_artifacts(key_algorithm: KeyAlgorithm) -> anyhow::Result<TestDiceArtifacts> {
        let dice_handover_cbor = generate_dice_handover_cbor(key_algorithm)?;
        let bcc_handover = bcc_handover_parse(&dice_handover_cbor)?;
        let dice_artifacts = DiceArtifactsWithDiceChain::from_diced_handover(bcc_handover)?;
        Ok(TestDiceArtifacts {
            cdi_attest: *dice_artifacts.cdi_attest(),
            dice_chain: dice_artifacts.dice_chain().to_vec(),
        })
    }

    fn certify_signing_key_ok(key_algorithm: KeyAlgorithm) -> anyhow::Result<()> {
        let dice_artifacts = create_dice_artifacts(key_algorithm)?;
        let key_certifier =
            KeyCertifier::try_new(&dice_artifacts.cdi_attest, &dice_artifacts.dice_chain)?;

        let subject_public_key = create_ec_public_key()?;
        let cert_bytes = key_certifier.certifySigningKey(
            "service_discovery.instance1",
            subject_public_key.to_cose_key()?.to_vec()?.as_slice(),
        )?;

        let cert = CoseSign1::from_slice(cert_bytes.as_slice())?;

        let android_dice_chain = Chain::from_cbor(&hwtrust_session(), &dice_artifacts.dice_chain)?;
        let cdi_leaf_claims = android_dice_chain.payloads().last().unwrap();

        let verified_claims = SignerCertificateClaims::verify(
            &cert,
            cdi_leaf_claims.subject(),
            cdi_leaf_claims.subject_public_key(),
        )?;

        assert_eq!(verified_claims.issuer, cdi_leaf_claims.subject());
        assert_eq!(verified_claims.subject, "service_discovery.instance1".to_owned());
        assert_eq!(verified_claims.subject_public_key, subject_public_key);

        Ok(())
    }

    fn create_key_certifier() -> anyhow::Result<KeyCertifier> {
        let dice_artifacts = create_dice_artifacts(KeyAlgorithm::EcdsaP256)?;
        KeyCertifier::try_new(&dice_artifacts.cdi_attest, &dice_artifacts.dice_chain)
    }

    #[test]
    fn certify_signing_key_ok_ed25519() -> anyhow::Result<()> {
        certify_signing_key_ok(KeyAlgorithm::Ed25519)
    }

    #[test]
    fn certify_signing_key_ok_ecdsa_p256() -> anyhow::Result<()> {
        certify_signing_key_ok(KeyAlgorithm::EcdsaP256)
    }

    #[test]
    fn certify_signing_key_ok_ecdsa_p384() -> anyhow::Result<()> {
        certify_signing_key_ok(KeyAlgorithm::EcdsaP384)
    }

    #[test]
    fn certify_signing_key_fails_cannot_deserialize() -> anyhow::Result<()> {
        let arbitrary_subject = "subj";
        let invalid_key_cbor = [1, 2, 3];

        let err = create_key_certifier()?
            .certifySigningKey(arbitrary_subject, &invalid_key_cbor)
            .expect_err("Certification of an invalid CBOR key must fail.");

        assert_eq!(err.exception_code(), binder::ExceptionCode::SERVICE_SPECIFIC);
        assert!(err.get_description().contains("Failed to deserialize CoseKey"));
        Ok(())
    }

    #[test]
    fn certify_signing_key_does_not_certify_eddsa_key() -> anyhow::Result<()> {
        let arbitrary_subject = "subj";

        let err = create_key_certifier()?
            .certifySigningKey(arbitrary_subject, create_eddsa_key().to_vec()?.as_slice())
            .expect_err("Certification of an EdDSA key must fail.");

        assert_eq!(err.exception_code(), binder::ExceptionCode::SERVICE_SPECIFIC);
        assert!(err.get_description().contains("Unsupported key type: Ed25519"));
        Ok(())
    }

    #[test]
    fn certify_signing_key_does_not_certify_empty_subject() -> anyhow::Result<()> {
        let empty_subject = "";
        let acceptable_key_cbor = create_ec_public_key()?.to_cose_key()?.to_vec()?;

        let err = create_key_certifier()?
            .certifySigningKey(empty_subject, &acceptable_key_cbor)
            .expect_err("Certification of an empty subject must fail.");

        assert_eq!(err.exception_code(), binder::ExceptionCode::SERVICE_SPECIFIC);
        assert!(err.get_description().contains(
            "Failed create certificate: Both issuer and subject must be non-empty strings"
        ));
        Ok(())
    }

    #[test]
    fn certify_signing_key_fails_on_key_not_supported_by_hwtrust() -> anyhow::Result<()> {
        let arbitrary_subject = "subj";
        // P_521 is not supported by hwtrust::publickey::PublicKey.
        let key_not_supported_by_hwtrust = create_ec_p_521_key().to_vec()?;

        let err = create_key_certifier()?
            .certifySigningKey(arbitrary_subject, &key_not_supported_by_hwtrust)
            .expect_err("Certification of a key not supported by hwtrust must fail.");

        assert_eq!(err.exception_code(), binder::ExceptionCode::SERVICE_SPECIFIC);
        assert!(err.get_description().contains("Invalid key type"));
        Ok(())
    }

    #[test]
    fn keycertifier_try_new_fails_on_invalid_dice_chain() -> anyhow::Result<()> {
        let dice_artifacts = create_dice_artifacts(KeyAlgorithm::Ed25519)?;
        let invalid_dice_chain = [1, 2, 3];

        KeyCertifier::try_new(&dice_artifacts.cdi_attest, &invalid_dice_chain)
            .err()
            .ok_or(anyhow::anyhow!("Initialization with invalid DICE chain must fail."))?;
        Ok(())
    }
}
