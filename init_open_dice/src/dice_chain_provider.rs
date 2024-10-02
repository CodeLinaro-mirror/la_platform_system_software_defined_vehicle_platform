// Copyright 2024 Google LLC

use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IDiceChainProvider::IDiceChainProvider;
use google_sdv_init_open_dice::binder;

/// Service that provides the Android SDV DICE chain over binder.
pub(crate) struct DiceChainProvider {
    /// The SDV Android DICE chain.
    pub android_dice_chain: Vec<u8>,
}

impl binder::Interface for DiceChainProvider {}

impl IDiceChainProvider for DiceChainProvider {
    fn getAndroidDiceChain(&self) -> binder::Result<Vec<u8>> {
        Ok(self.android_dice_chain.clone())
    }
}
