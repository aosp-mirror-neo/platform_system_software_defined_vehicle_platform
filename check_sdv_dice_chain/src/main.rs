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

//! This crate provides the `check_sdv_dice_chain` CLI utility.
//! It connects to the `init_open_dice` service over Binder, retrieves
//! the Android SDV DICE chain, and validates it against the SDV Profile for DICE.

use anyhow::{Context, Result};
use dice_chain_verifier::VerifiedSdvDiceChain;
use google_sdv_init_open_dice::aidl::google::sdv::init_open_dice::IDiceChainProvider::IDiceChainProvider;
use google_sdv_init_open_dice::binder;

fn main() -> Result<()> {
    let service_identifier = "google.sdv.init_open_dice.IDiceChainProvider/default";

    // Connect to the service
    let dice_chain_provider: binder::Strong<dyn IDiceChainProvider> =
        binder::get_interface(service_identifier)
            .with_context(|| format!("Failed to connect to {}", service_identifier))?;

    // Call the method
    let dice_chain =
        dice_chain_provider.getAndroidDiceChain().context("Failed to call getAndroidDiceChain")?;

    let verified_chain =
        VerifiedSdvDiceChain::from_cbor(&dice_chain).context("Failed to verify the DICE chain")?;

    println!("Successfully verified the DICE chain against the SDV profile.");
    println!("VM Instance Name: {}", verified_chain.vm_instance_name);

    Ok(())
}
