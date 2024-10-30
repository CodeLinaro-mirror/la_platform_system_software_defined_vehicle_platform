// Copyright 2024 Google LLC

//! An utility that prints the Android SDV DICE chain's root (UDS) public key.

use anyhow::Context;
use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IDiceChainProvider::{
    BpDiceChainProvider, IDiceChainProvider,
};
use hwtrust::dice::Chain;
use hwtrust::session::{Options, Session};

// TODO: b/374313740 - Share this code with init_open_dice
fn hwtrust_session() -> Session {
    use hwtrust::dice::ProfileVersion;
    use hwtrust::session::DiceProfileRange;

    let mut session = Session {
        options: Options {
            dice_profile_range: DiceProfileRange::new(
                ProfileVersion::Android15,
                ProfileVersion::Android16,
            ),
            ..Default::default()
        },
    };
    session.set_allow_any_mode(true);
    session
}

fn get_dice_chain_provider_service() -> anyhow::Result<binder::Strong<dyn IDiceChainProvider>> {
    let dice_chain_provider: &str = <BpDiceChainProvider as IDiceChainProvider>::get_descriptor();
    let dice_chain_provider_service_name = format!("{dice_chain_provider}/default");
    binder::get_interface(&dice_chain_provider_service_name)
        .context("Failed to get dice_chain_provider service")
}

fn main() -> anyhow::Result<()> {
    let dice_chain_provider = get_dice_chain_provider_service()?;
    let dice_chain_cbor =
        dice_chain_provider.getAndroidDiceChain().context("Failed to obtain the DICE chain")?;
    let chain = Chain::from_cbor(&hwtrust_session(), &dice_chain_cbor)
        .context("Failed to parse dice chain CBOR")?;
    let pubkey_pem = chain.root_public_key().to_pem();
    println!("{pubkey_pem}");
    Ok(())
}
