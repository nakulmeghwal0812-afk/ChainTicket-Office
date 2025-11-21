#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Symbol, symbol_short};

#[contract]
pub struct ChainTicketOffice;

#[contractimpl]
impl ChainTicketOffice {
    // -----------------------------------
    // INITIALIZE OWNER (owner passed manually)
    // -----------------------------------
    pub fn initialize(env: Env, owner: Address) {
        env.storage()
            .persistent()
            .set(&symbol_short!("OWNER"), &owner);
    }

    // -----------------------------------
    // BUY TICKET (buyer must pass their address)
    // -----------------------------------
    pub fn buy_ticket(env: Env, buyer: Address, event: Symbol) {
        let key = (symbol_short!("TICKET"), buyer.clone(), event.clone());
        env.storage().persistent().set(&key, &true);
    }

    // -----------------------------------
    // CHECK IF BUYER HAS TICKET
    // -----------------------------------
    pub fn has_ticket(env: Env, buyer: Address, event: Symbol) -> bool {
        let key = (symbol_short!("TICKET"), buyer, event);
        env.storage().persistent().get(&key).unwrap_or(false)
    }

    // -----------------------------------
    // GET OWNER
    // -----------------------------------
    pub fn get_owner(env: Env) -> Address {
        env.storage()
            .persistent()
            .get::<_, Address>(&symbol_short!("OWNER"))
            .unwrap()
    }
}
