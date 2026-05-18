#![cfg(test)]
use super::*;
use soroban_sdk::{Env, String};

#[test]
fn test_todo_flow() {
    let env = Env::default();
    let contract_id = env.register_contract(None, TodoContract);
    let client = TodoContractClient::new(&env, &contract_id);

    // 1. Initial count should be 0
    assert_eq!(client.get_count(), 0);

    // 2. Add a task
    let task_text = String::from_str(&env, "Finish my SE assignment");
    let task_id = client.add_todo(&task_text);
    
    // 3. Verify count and content match expectation
    assert_eq!(task_id, 1);
    assert_eq!(client.get_count(), 1);
    assert_eq!(client.get_todo(&1), task_text);

    // 4. Verify fallback state handles non-existent IDs gracefully
    assert_eq!(client.get_todo(&99), String::from_str(&env, "Not Found"));
}