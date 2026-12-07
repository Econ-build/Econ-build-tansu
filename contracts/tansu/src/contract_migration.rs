use soroban_sdk::contractimpl;

use crate::{MigrationTrait, Econ-build-tansu, TansuArgs, TansuClient};

/// Data migrations of a contract upgrade go here, as admin calls of
/// `MigrationTrait`. v4 needs none: the v3 migration has run on mainnet.
#[contractimpl]
impl MigrationTrait for Econ-build-tansu {}
