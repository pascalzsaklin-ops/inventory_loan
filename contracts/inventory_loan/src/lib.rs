#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map};

#[contract]
pub struct InventoryLoan;

#[contractimpl]
impl InventoryLoan {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
        env.storage().instance().set(&"loan_count", &0u64);
    }

    /// Store owner requests a loan backed by inventory.
    pub fn request_loan(env: Env, store: Address, inventory_value: u64, loan_amount: u64) -> u64 {
        store.require_auth();

        let loan_count: u64 = env
            .storage()
            .instance()
            .get(&"loan_count")
            .unwrap_or(0u64);

        let next_id = loan_count + 1;

        let loan_data = (store.clone(), store.clone(), inventory_value, loan_amount, false);

        let mut loans: Map<u64, (Address, Address, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"loans")
            .unwrap_or(Map::new(&env));

        loans.set(next_id, loan_data);
        env.storage().instance().set(&"loans", &loans);
        env.storage().instance().set(&"loan_count", &next_id);

        next_id
    }

    /// Lender approves a loan, storing the lender address and finalizing terms.
    pub fn approve_loan(env: Env, loan_id: u64, lender: Address) {
        lender.require_auth();

        let mut loans: Map<u64, (Address, Address, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"loans")
            .unwrap_or(Map::new(&env));

        if let Some((store, _, inventory_value, loan_amount, repaid)) = loans.get(loan_id) {
            loans.set(loan_id, (store, lender, inventory_value, loan_amount, repaid));
            env.storage().instance().set(&"loans", &loans);
        } else {
            panic!("Loan not found");
        }
    }

    /// Store owner repays the loan.
    pub fn repay_loan(env: Env, loan_id: u64) {
        let mut loans: Map<u64, (Address, Address, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"loans")
            .unwrap_or(Map::new(&env));

        if let Some((store, lender, inventory_value, loan_amount, repaid)) = loans.get(loan_id) {
            if repaid {
                panic!("Loan already repaid");
            }
            loans.set(loan_id, (store, lender, inventory_value, loan_amount, true));
            env.storage().instance().set(&"loans", &loans);
        } else {
            panic!("Loan not found");
        }
    }

    /// Get loan details by loan ID.
    /// Returns (store, lender, inventory_value, loan_amount, repaid)
    pub fn get_loan(env: Env, loan_id: u64) -> (Address, Address, u64, u64, bool) {
        let loans: Map<u64, (Address, Address, u64, u64, bool)> = env
            .storage()
            .instance()
            .get(&"loans")
            .unwrap_or(Map::new(&env));

        loans.get(loan_id).unwrap_or_else(|| panic!("Loan not found"))
    }
}
