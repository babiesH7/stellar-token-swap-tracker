#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, panic_with_error, symbol_short, Address,
    Env, String,
};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SwapStatus {
    Pending,
    Success,
    Failed,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SwapOrder {
    pub id: u32,
    pub user: Address,
    pub from_token: String,
    pub to_token: String,
    pub amount: i128,
    pub expected_receive: i128,
    pub status: SwapStatus,
    pub tx_hash: String,
    pub fail_reason: String,
}

#[contracttype]
pub enum DataKey {
    NextId,
    SwapOrder(u32),
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum SwapError {
    InvalidAmount = 1,
    InvalidQuote = 2,
    OrderNotFound = 3,
    NotOrderOwner = 4,
    AlreadyFinalized = 5,
}

#[contract]
pub struct TokenSwapTracker;

#[contractimpl]
impl TokenSwapTracker {
    pub fn create_swap(
        env: Env,
        user: Address,
        from_token: String,
        to_token: String,
        amount: i128,
        expected_receive: i128,
    ) -> u32 {
        user.require_auth();

        if amount <= 0 {
            panic_with_error!(&env, SwapError::InvalidAmount);
        }

        if expected_receive <= 0 {
            panic_with_error!(&env, SwapError::InvalidQuote);
        }

        let id: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::NextId)
            .unwrap_or(1);

        let order = SwapOrder {
            id,
            user: user.clone(),
            from_token,
            to_token,
            amount,
            expected_receive,
            status: SwapStatus::Pending,
            tx_hash: String::from_str(&env, ""),
            fail_reason: String::from_str(&env, ""),
        };

        env.storage()
            .persistent()
            .set(&DataKey::SwapOrder(id), &order);

        env.storage()
            .persistent()
            .set(&DataKey::NextId, &(id + 1));

        env.events()
            .publish((symbol_short!("created"), user), id);

        id
    }

    pub fn mark_success(
        env: Env,
        user: Address,
        order_id: u32,
        tx_hash: String,
    ) -> SwapOrder {
        user.require_auth();

        let mut order = load_order(&env, order_id);

        if order.user != user {
            panic_with_error!(&env, SwapError::NotOrderOwner);
        }

        if order.status != SwapStatus::Pending {
            panic_with_error!(&env, SwapError::AlreadyFinalized);
        }

        order.status = SwapStatus::Success;
        order.tx_hash = tx_hash;

        env.storage()
            .persistent()
            .set(&DataKey::SwapOrder(order_id), &order);

        env.events()
            .publish((symbol_short!("success"), user), order_id);

        order
    }

    pub fn mark_failed(
        env: Env,
        user: Address,
        order_id: u32,
        reason: String,
    ) -> SwapOrder {
        user.require_auth();

        let mut order = load_order(&env, order_id);

        if order.user != user {
            panic_with_error!(&env, SwapError::NotOrderOwner);
        }

        if order.status != SwapStatus::Pending {
            panic_with_error!(&env, SwapError::AlreadyFinalized);
        }

        order.status = SwapStatus::Failed;
        order.fail_reason = reason;

        env.storage()
            .persistent()
            .set(&DataKey::SwapOrder(order_id), &order);

        env.events()
            .publish((symbol_short!("failed"), user), order_id);

        order
    }

    pub fn get_swap(env: Env, order_id: u32) -> SwapOrder {
        load_order(&env, order_id)
    }

    pub fn get_status(env: Env, order_id: u32) -> SwapStatus {
        let order = load_order(&env, order_id);
        order.status
    }
}

fn load_order(env: &Env, order_id: u32) -> SwapOrder {
    match env
        .storage()
        .persistent()
        .get(&DataKey::SwapOrder(order_id))
    {
        Some(order) => order,
        None => panic_with_error!(env, SwapError::OrderNotFound),
    }
}