#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env};
use soroban_sdk::token::Client as TokenClient;

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    Token,
    Order(Address),
    Buyer(Address),
}

#[contract]
pub struct CacaoConnect;

#[contractimpl]
impl CacaoConnect {
    pub fn initialize(env: Env, admin: Address, token: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("Already initialized");
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Token, &token);
    }

    pub fn create_order(env: Env, buyer: Address, farmer: Address, amount: i128) {
        buyer.require_auth();
        let order_key = DataKey::Order(farmer.clone());
        if env.storage().persistent().has(&order_key) {
            panic!("Active order exists");
        }

        let token_id: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token_client = TokenClient::new(&env, &token_id);
        token_client.transfer(&buyer, &env.current_contract_address(), &amount);

        env.storage().persistent().set(&order_key, &amount);
        env.storage().persistent().set(&DataKey::Buyer(farmer), &buyer);
    }

    pub fn confirm_delivery(env: Env, buyer: Address, farmer: Address) {
        buyer.require_auth();
        let buyer_key = DataKey::Buyer(farmer.clone());
        let stored_buyer: Address = env.storage().persistent().get(&buyer_key).unwrap();
        if buyer != stored_buyer { panic!("Wrong buyer"); }

        let order_key = DataKey::Order(farmer.clone());
        let amount: i128 = env.storage().persistent().get(&order_key).unwrap();

        env.storage().persistent().remove(&order_key);
        env.storage().persistent().remove(&buyer_key);

        let token_id: Address = env.storage().instance().get(&DataKey::Token).unwrap();
        let token_client = TokenClient::new(&env, &token_id);
        token_client.transfer(&env.current_contract_address(), &farmer, &amount);
    }
    
    pub fn get_order_amount(env: Env, farmer: Address) -> i128 {
        env.storage().persistent().get(&DataKey::Order(farmer)).unwrap_or(0)
    }
}

#[cfg(test)]
mod test;