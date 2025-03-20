// Copyright 2025 Google LLC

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
    use diced_open_dice::{bcc_handover_parse, KeyAlgorithm};
    use hwtrust::{dice::Chain, publickey::PublicKey};
    use open_dice_driver::DiceArtifactsWithDiceChain;
    use openssl::pkey::{PKey, Private};
    use sample_dice_handover::{dice_artifacts_to_value, SdvDiceArtifactsBuilder};
    use sdv_dice::hwtrust_session;

    fn generate_dice_handover_cbor(key_algorithm: KeyAlgorithm) -> anyhow::Result<Vec<u8>> {
        let dice_artifacts = SdvDiceArtifactsBuilder::new_with_sample_values()
            .with_key_algorithm(key_algorithm)
            .build()?;
        Ok(dice_artifacts_to_value(dice_artifacts)?.to_vec()?)
    }

    fn certify_signing_key_ok(key_algorithm: KeyAlgorithm) -> anyhow::Result<()> {
        let dice_handover_cbor = generate_dice_handover_cbor(key_algorithm)?;
        let bcc_handover = bcc_handover_parse(&dice_handover_cbor)?;
        let dice_artifacts = DiceArtifactsWithDiceChain::from_diced_handover(bcc_handover)?;

        let subject_private_key: PKey<Private> = build_ec_private_key()?.try_into()?;
        let subject_public_key: PublicKey =
            public_from_private(&subject_private_key)?.try_into()?;

        let key_certifier =
            KeyCertifier::try_new(dice_artifacts.cdi_attest(), dice_artifacts.dice_chain())?;

        let cert_bytes = key_certifier.certifySigningKey(
            "service_discovery.instance1",
            subject_public_key.to_cose_key()?.to_vec()?.as_slice(),
        )?;

        let cert = CoseSign1::from_slice(cert_bytes.as_slice())?;

        let android_dice_chain = Chain::from_cbor(&hwtrust_session(), dice_artifacts.dice_chain())?;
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
}
