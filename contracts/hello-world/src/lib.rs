#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, token, Address, Bytes, BytesN, Env};

#[contracttype]
#[derive(Clone)]
pub struct Order {
    pub host: Address,
    pub vendor: Address,
    pub token: Address,
    pub price: i128,
    pub deadline: u64,
}

#[contracttype]
pub enum Key {
    Count,
    Order(u32),
    Paid(u32, Address),
}

#[contract]
pub struct AsoEbiLock;

#[contractimpl]
impl AsoEbiLock {
    pub fn create_order(env: Env, host: Address, vendor: Address,
        token: Address, price: i128, deadline: u64) -> u32 {
        host.require_auth();
        assert!(price > 0, "price must be positive");
        assert!(deadline > env.ledger().timestamp(), "deadline has passed");
        let id: u32 = env.storage().instance().get(&Key::Count).unwrap_or(0) + 1;
        env.storage().instance().set(&Key::Count, &id);
        let order = Order { host, vendor, token, price, deadline };
        env.storage().persistent().set(&Key::Order(id), &order);
        id
    }

    // Guest locks money with the fingerprint of a secret pickup code
    pub fn pay(env: Env, id: u32, guest: Address, code_hash: BytesN<32>) {
        guest.require_auth();
        let order: Order = env.storage().persistent().get(&Key::Order(id)).unwrap();
        assert!(env.ledger().timestamp() < order.deadline, "order closed");
        let key = Key::Paid(id, guest.clone());
        assert!(!env.storage().persistent().has(&key), "already paid");
        token::Client::new(&env, &order.token)
            .transfer(&guest, &env.current_contract_address(), &order.price);
        env.storage().persistent().set(&key, &code_hash);
    }

    // At pickup, vendor enters the guest's code and is paid
    pub fn collect(env: Env, id: u32, guest: Address, code: Bytes) {
        let order: Order = env.storage().persistent().get(&Key::Order(id)).unwrap();
        order.vendor.require_auth();
        let saved: BytesN<32> = env.storage().persistent()
            .get(&Key::Paid(id, guest.clone())).unwrap();
        assert!(env.crypto().sha256(&code).to_bytes() == saved, "wrong code");
        Self::release(&env, id, &guest, &order, &order.vendor);
    }

    // Not collected by the deadline, so the guest gets money back
    pub fn refund(env: Env, id: u32, guest: Address) {
        guest.require_auth();
        let order: Order = env.storage().persistent().get(&Key::Order(id)).unwrap();
        assert!(env.ledger().timestamp() >= order.deadline, "too early");
        Self::release(&env, id, &guest, &order, &guest);
    }
}

impl AsoEbiLock {
    fn release(env: &Env, id: u32, guest: &Address, order: &Order, to: &Address) {
        let key = Key::Paid(id, guest.clone());
        assert!(env.storage().persistent().has(&key), "nothing locked");
        env.storage().persistent().remove(&key);
        token::Client::new(env, &order.token)
            .transfer(&env.current_contract_address(), to, &order.price);
    }
}