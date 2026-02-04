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
