// Copyright 2025 Google LLC

package google.sdv.init_open_dice;

interface IKeyCertifier {
    /**
     * Creates a certificate for an ECDSA key that can be used for
     * verifying digital signatures, other than signatures on certificates.
     *
     * The ECDSA key must be either P-256 (preferably) or P-384. Such a key can
     * participate in TLS handshakes.
     *
     * The result will be a certificate encoded as a COSE_Sign1 message
     * with a CBOR Web Token as payload (RFC 8392), signed by CDI_Leaf,
     * with key usage "digital signature".
     *
     * @param subject The certificate's subject.
     * @param subjectPubliKey An EC public key, encoded as a COSE_Key (RFC 8152)
     * @return A COSE_Sign1 for the given key, signed by CDI_Leaf.
     */
    byte[] certifySigningKey(in String subject, in byte[] subjectPublicKey);
}
