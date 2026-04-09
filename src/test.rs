#![cfg(test)]
use super::*; // This imports CacaoConnect and CacaoConnectClient from lib.rs
use soroban_sdk::{testutils::Address as _, Address, Env};
use soroban_sdk::token::StellarAssetClient;
use soroban_sdk::token::Client as TokenClient;

fn setup_test(env: &Env) -> (CacaoConnectClient<'_>, Address, Address, Address, TokenClient<'_>) {
    let admin = Address::generate(env);
    let buyer = Address::generate(env);
    let farmer = Address::generate(env);
    
    let token_admin = Address::generate(env);
    let token_addr = env.register_stellar_asset_contract(token_admin);
    let token_client = TokenClient::new(env, &token_addr);
    let token_admin_client = StellarAssetClient::new(env, &token_addr);
    
    let contract_id = env.register_contract(None, CacaoConnect);
    let client = CacaoConnectClient::new(env, &contract_id);
    
    client.initialize(&admin, &token_addr);
    token_admin_client.mint(&buyer, &2000);
    
    (client, buyer, farmer, token_addr, token_client)
}

#[test]
fn test_1_happy_path() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, buyer, farmer, _, token_client) = setup_test(&env);

    client.create_order(&buyer, &farmer, &1000);
    assert_eq!(client.get_order_amount(&farmer), 1000);

    client.confirm_delivery(&buyer, &farmer);
    assert_eq!(token_client.balance(&farmer), 1000);
}

#[test]
#[should_panic]
fn test_2_edge_case_unauthorized_release() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, buyer, farmer, _, _) = setup_test(&env);
    client.confirm_delivery(&buyer, &farmer);
}

#[test]
fn test_3_state_verification() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, buyer, farmer, _, _) = setup_test(&env);
    client.create_order(&buyer, &farmer, &750);
    assert_eq!(client.get_order_amount(&farmer), 750);
}

#[test]
#[should_panic(expected = "Active order exists")]
fn test_4_edge_case_duplicate_order() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, buyer, farmer, _, _) = setup_test(&env);
    client.create_order(&buyer, &farmer, &100);
    client.create_order(&buyer, &farmer, &100);
}

#[test]
#[should_panic]
fn test_5_edge_case_double_release() {
    let env = Env::default();
    env.mock_all_auths();
    let (client, buyer, farmer, _, _) = setup_test(&env);
    client.create_order(&buyer, &farmer, &100);
    client.confirm_delivery(&buyer, &farmer);
    client.confirm_delivery(&buyer, &farmer);
}