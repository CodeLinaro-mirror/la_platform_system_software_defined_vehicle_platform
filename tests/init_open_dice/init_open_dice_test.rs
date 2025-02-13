// Copyright 2024 Google LLC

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
fn dice_chain_from_init_open_dice_is_a_valid_sdv_android_dice_chain() -> anyhow::Result<()> {
    let dice_chain_provider = get_dice_chain_provider_service()?;

    let dice_chain =
        dice_chain_provider.getAndroidDiceChain().context("Failed to obtain the DICE chain")?;
    VerifiedSdvDiceChain::from_cbor(&dice_chain).context("Failed to verify the DICE chain")?;
    Ok(())
}
