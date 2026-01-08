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
use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IDiceChainProvider::{
    BnDiceChainProvider, BpDiceChainProvider, IDiceChainProvider,
};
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

impl DiceChainProvider {
    pub fn move_service_to_binder(self) -> anyhow::Result<()> {
        let dice_chain_provider_binder =
            BnDiceChainProvider::new_binder(self, binder::BinderFeatures::default());
        let service_identifier =
            <BpDiceChainProvider as IDiceChainProvider>::get_descriptor().to_owned() + "/default";
        binder::add_service(&service_identifier, dice_chain_provider_binder.as_binder())
            .with_context(|| format!("Failed to register {service_identifier}"))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_android_dice_chain_returns_dice_chain() {
        let dice_chain = vec![1, 2, 3];
        let dice_chain_provider = DiceChainProvider { android_dice_chain: dice_chain.clone() };
        assert_eq!(dice_chain_provider.getAndroidDiceChain().unwrap(), dice_chain);
    }
}
