#![no_std]

use soroban_sdk::{
    contract, contractimpl, Address, Env, String, 
    symbol_short
};

mod storage;
mod errors;

use storage::DataKey;
use errors::TokenError;

const MAX_DECIMALS: u32 = 18;
const MAX_NAME_LENGTH: u32 = 100;
const MAX_SYMBOL_LENGTH: u32 = 32;

pub trait TokenTrait {
    fn initialize(
        env: Env, 
        admin: Address, 
        name: String, 
        symbol: String,
        decimals: u32
    ) -> Result<(), TokenError>;
    
    fn mint(env: Env, to: Address, amount: i128) -> Result<(), TokenError>;
    fn burn(env: Env, from: Address, amount: i128) -> Result<(), TokenError>;
    fn balance(env: Env, account: Address) -> i128;
    fn transfer(env: Env, from: Address, to: Address, amount: i128) -> Result<(), TokenError>;
    fn approve(env: Env, from: Address, spender: Address, amount: i128) -> Result<(), TokenError>;
    fn allowance(env: Env, from: Address, spender: Address) -> i128;
    fn transfer_from(env: Env, spender: Address, from: Address, to: Address, amount: i128) -> Result<(), TokenError>;
    fn name(env: Env) -> String;
    fn symbol(env: Env) -> String;
    fn decimals(env: Env) -> u32;
    fn total_supply(env: Env) -> i128;
    fn admin(env: Env) -> Address;
}

#[contract]
pub struct TokenBDB;

#[contractimpl]
impl TokenTrait for TokenBDB {
    fn initialize(
        env: Env, 
        admin: Address, 
        name: String, 
        symbol: String,
        decimals: u32
    ) -> Result<(), TokenError> {
        if env.storage().instance().has(&DataKey::Initialized) {
            return Err(TokenError::AlreadyInitialized);
        }
        
        if decimals > MAX_DECIMALS {
            return Err(TokenError::InvalidDecimals);
        }
        
        if name.len() == 0 || name.len() > MAX_NAME_LENGTH {
            return Err(TokenError::InvalidMetadata);
        }
        
        if symbol.len() == 0 || symbol.len() > MAX_SYMBOL_LENGTH {
            return Err(TokenError::InvalidMetadata);
        }
        
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::TokenName, &name);
        env.storage().instance().set(&DataKey::TokenSymbol, &symbol);
        env.storage().instance().set(&DataKey::Decimals, &decimals);
        env.storage().instance().set(&DataKey::TotalSupply, &0i128);
        env.storage().instance().set(&DataKey::Initialized, &true);
        
        env.events().publish(
            (symbol_short!("init"), admin.clone()),
            (name.clone(), symbol.clone(), decimals)
        );
        
        Ok(())
    }
    
    fn mint(env: Env, to: Address, amount: i128) -> Result<(), TokenError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(TokenError::NotInitialized);
        }
        
        if amount <= 0 {
            return Err(TokenError::InvalidAmount);
        }
        
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap();
        admin.require_auth();
        
        let current_supply: i128 = env.storage().instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0);
        
        let new_supply = current_supply.checked_add(amount)
            .ok_or(TokenError::OverflowError)?;
        
        let current_balance: i128 = env.storage().persistent()
            .get(&DataKey::Balance(to.clone()))
            .unwrap_or(0);
        
        let new_balance = current_balance.checked_add(amount)
            .ok_or(TokenError::OverflowError)?;
        
        env.storage().instance().set(&DataKey::TotalSupply, &new_supply);
        env.storage().persistent().set(&DataKey::Balance(to.clone()), &new_balance);
        env.storage().persistent().extend_ttl(&DataKey::Balance(to.clone()), 100_000, 200_000);
        
        env.events().publish(
            (symbol_short!("mint"), admin),
            (to, amount)
        );
        
        Ok(())
    }
    
    fn burn(env: Env, from: Address, amount: i128) -> Result<(), TokenError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(TokenError::NotInitialized);
        }
        
        if amount <= 0 {
            return Err(TokenError::InvalidAmount);
        }
        
        from.require_auth();
        
        let current_balance: i128 = env.storage().persistent()
            .get(&DataKey::Balance(from.clone()))
            .unwrap_or(0);
        
        if current_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }
        
        let new_balance = current_balance - amount;
        
        let current_supply: i128 = env.storage().instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0);
        
        let new_supply = current_supply.checked_sub(amount)
            .ok_or(TokenError::OverflowError)?;
        
        env.storage().instance().set(&DataKey::TotalSupply, &new_supply);
        
        if new_balance == 0 {
            env.storage().persistent().remove(&DataKey::Balance(from.clone()));
        } else {
            env.storage().persistent().set(&DataKey::Balance(from.clone()), &new_balance);
            env.storage().persistent().extend_ttl(&DataKey::Balance(from.clone()), 100_000, 200_000);
        }
        
        env.events().publish(
            (symbol_short!("burn"), from.clone()),
            amount
        );
        
        Ok(())
    }
    
    fn balance(env: Env, account: Address) -> i128 {
        env.storage().persistent()
            .get(&DataKey::Balance(account))
            .unwrap_or(0)
    }
    
    fn transfer(
        env: Env, 
        from: Address, 
        to: Address, 
        amount: i128
    ) -> Result<(), TokenError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(TokenError::NotInitialized);
        }
        
        if amount <= 0 {
            return Err(TokenError::InvalidAmount);
        }
        
        if from == to {
            return Err(TokenError::InvalidRecipient);
        }
        
        from.require_auth();
        
        let from_balance: i128 = env.storage().persistent()
            .get(&DataKey::Balance(from.clone()))
            .unwrap_or(0);
        
        if from_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }
        
        let new_from_balance = from_balance - amount;
        let to_balance: i128 = env.storage().persistent()
            .get(&DataKey::Balance(to.clone()))
            .unwrap_or(0);
        
        let new_to_balance = to_balance.checked_add(amount)
            .ok_or(TokenError::OverflowError)?;
        
        if new_from_balance == 0 {
            env.storage().persistent().remove(&DataKey::Balance(from.clone()));
        } else {
            env.storage().persistent().set(&DataKey::Balance(from.clone()), &new_from_balance);
            env.storage().persistent().extend_ttl(&DataKey::Balance(from.clone()), 100_000, 200_000);
        }
        
        env.storage().persistent().set(&DataKey::Balance(to.clone()), &new_to_balance);
        env.storage().persistent().extend_ttl(&DataKey::Balance(to.clone()), 100_000, 200_000);
        
        env.events().publish(
            (symbol_short!("transfer"), from, to.clone()),
            amount
        );
        
        Ok(())
    }
    
    fn approve(
        env: Env, 
        from: Address, 
        spender: Address, 
        amount: i128
    ) -> Result<(), TokenError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(TokenError::NotInitialized);
        }
        
        if amount < 0 {
            return Err(TokenError::InvalidAmount);
        }
        
        from.require_auth();
        
        if amount == 0 {
            env.storage().persistent().remove(&DataKey::Allowance(from.clone(), spender.clone()));
        } else {
            env.storage().persistent().set(&DataKey::Allowance(from.clone(), spender.clone()), &amount);
            env.storage().persistent().extend_ttl(&DataKey::Allowance(from.clone(), spender.clone()), 100_000, 200_000);
        }
        
        env.events().publish(
            (symbol_short!("approve"), from, spender.clone()),
            amount
        );
        
        Ok(())
    }
    
    fn allowance(env: Env, from: Address, spender: Address) -> i128 {
        env.storage().persistent()
            .get(&DataKey::Allowance(from, spender))
            .unwrap_or(0)
    }
    
    fn transfer_from(
        env: Env, 
        spender: Address, 
        from: Address, 
        to: Address, 
        amount: i128
    ) -> Result<(), TokenError> {
        if !env.storage().instance().has(&DataKey::Initialized) {
            return Err(TokenError::NotInitialized);
        }
        
        if amount <= 0 {
            return Err(TokenError::InvalidAmount);
        }
        
        if from == to {
            return Err(TokenError::InvalidRecipient);
        }
        
        spender.require_auth();
        
        let allowance: i128 = env.storage().persistent()
            .get(&DataKey::Allowance(from.clone(), spender.clone()))
            .unwrap_or(0);
        
        if allowance < amount {
            return Err(TokenError::InsufficientAllowance);
        }
        
        let from_balance: i128 = env.storage().persistent()
            .get(&DataKey::Balance(from.clone()))
            .unwrap_or(0);
        
        if from_balance < amount {
            return Err(TokenError::InsufficientBalance);
        }
        
        let new_allowance = allowance - amount;
        let new_from_balance = from_balance - amount;
        let to_balance: i128 = env.storage().persistent()
            .get(&DataKey::Balance(to.clone()))
            .unwrap_or(0);
        
        let new_to_balance = to_balance.checked_add(amount)
            .ok_or(TokenError::OverflowError)?;
        
        if new_from_balance == 0 {
            env.storage().persistent().remove(&DataKey::Balance(from.clone()));
        } else {
            env.storage().persistent().set(&DataKey::Balance(from.clone()), &new_from_balance);
            env.storage().persistent().extend_ttl(&DataKey::Balance(from.clone()), 100_000, 200_000);
        }
        
        env.storage().persistent().set(&DataKey::Balance(to.clone()), &new_to_balance);
        env.storage().persistent().extend_ttl(&DataKey::Balance(to.clone()), 100_000, 200_000);
        
        if new_allowance == 0 {
            env.storage().persistent().remove(&DataKey::Allowance(from.clone(), spender.clone()));
        } else {
            env.storage().persistent().set(&DataKey::Allowance(from.clone(), spender.clone()), &new_allowance);
            env.storage().persistent().extend_ttl(&DataKey::Allowance(from.clone(), spender.clone()), 100_000, 200_000);
        }
        
        env.events().publish(
            (symbol_short!("transfer"), from, to.clone()),
            amount
        );
        
        Ok(())
    }
    
    fn name(env: Env) -> String {
        if !env.storage().instance().has(&DataKey::Initialized) {
            panic!("Contract not initialized");
        }
        env.storage().instance().get(&DataKey::TokenName).unwrap()
    }
    
    fn symbol(env: Env) -> String {
        if !env.storage().instance().has(&DataKey::Initialized) {
            panic!("Contract not initialized");
        }
        env.storage().instance().get(&DataKey::TokenSymbol).unwrap()
    }
    
    fn decimals(env: Env) -> u32 {
        if !env.storage().instance().has(&DataKey::Initialized) {
            panic!("Contract not initialized");
        }
        env.storage().instance().get(&DataKey::Decimals).unwrap()
    }
    
    fn total_supply(env: Env) -> i128 {
        env.storage().instance()
            .get(&DataKey::TotalSupply)
            .unwrap_or(0)
    }
    
    fn admin(env: Env) -> Address {
        if !env.storage().instance().has(&DataKey::Initialized) {
            panic!("Contract not initialized");
        }
        env.storage().instance().get(&DataKey::Admin).unwrap()
    }
}