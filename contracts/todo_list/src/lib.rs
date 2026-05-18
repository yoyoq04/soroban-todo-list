#![no_std]
use soroban_sdk::{contract, contractimpl, Env, Symbol, String, symbol_short};

// Define state keys using symbols for efficiency
const TODO_COUNT: Symbol = symbol_short!("COUNT");
const TODO_DATA: Symbol = symbol_short!("TODO");

#[contract]
pub struct TodoContract;

#[contractimpl]
impl TodoContract {
    // Add a new To-Do item and return its ID
    pub fn add_todo(env: Env, text: String) -> u32 {
        // Retrieve the current count or default to 0
        let mut count: u32 = env.storage().instance().get(&TODO_COUNT).unwrap_or(0);
        count += 1;

        // Use a tuple (Prefix, ID) as a composite key to safely isolate data namespaces
        let key = (TODO_DATA, count);
        
        // Use persistent storage for individual items to optimize network fees
        env.storage().persistent().set(&key, &text);
        
        // Update the global count tracker in instance storage
        env.storage().instance().set(&TODO_COUNT, &count);

        count
    }

    // Retrieve a To-Do item by its ID
    pub fn get_todo(env: Env, id: u32) -> String {
        let key = (TODO_DATA, id);
        env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| String::from_str(&env, "Not Found"))
    }

    // Get total number of tasks
    pub fn get_count(env: Env) -> u32 {
        env.storage().instance().get(&TODO_COUNT).unwrap_or(0)
    }
}

mod test;