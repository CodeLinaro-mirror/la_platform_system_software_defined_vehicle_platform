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
use dice_chain_verifier::VerifiedSdvDiceChain;
use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IDiceChainProvider::{
    BpDiceChainProvider, IDiceChainProvider,
};

fn get_dice_chain_provider_service() -> anyhow::Result<binder::Strong<dyn IDiceChainProvider>> {
    let dice_chain_provider: &str = <BpDiceChainProvider as IDiceChainProvider>::get_descriptor();
    let dice_chain_provider_service_name = format!("{dice_chain_provider}/default");
    binder::get_interface(&dice_chain_provider_service_name)
        .context("Failed to get dice_chain_provider service")
}

// This integration test verifies that
// 1. the IDiceChainProvider binder service is available, thus, init_open_dice is running on the
//    system,
// 2. that the DICE chain that it loads from the platform and provides on the interface is a valid
//    Android SDV DICE chain.
// Thus, this test can be used to verify the platform integration of the Android SDV DICE chain.
#[test]
fn android_sdv_dice_chain_is_valid() -> anyhow::Result<()> {
    let dice_chain_provider = get_dice_chain_provider_service()?;

    let dice_chain =
        dice_chain_provider.getAndroidDiceChain().context("Failed to obtain the DICE chain")?;
    VerifiedSdvDiceChain::from_cbor(&dice_chain).context("Failed to verify the DICE chain")?;
    Ok(())
}
