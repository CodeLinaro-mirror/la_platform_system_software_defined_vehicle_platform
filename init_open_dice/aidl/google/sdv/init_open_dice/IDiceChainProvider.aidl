// Copyright 2024 Google LLC

package google.sdv.init_open_dice;

interface IDiceChainProvider {
    /**
     * Returns the Android SDV DICE chain, in CBOR.
     *
     * As specified in the SDV Profile for DICE.
     */
    byte[] getAndroidDiceChain();
}
