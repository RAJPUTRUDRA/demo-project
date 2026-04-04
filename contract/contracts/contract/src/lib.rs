#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, Address, Env, Symbol, Vec, Map
};

// =====================
// 📦 Data Structures
// =====================

#[contracttype]
#[derive(Clone)]
pub struct Fund {
    pub creator: Address,
    pub name: Symbol,
    pub balance: i128,
}

#[contracttype]
#[derive(Clone)]
pub struct Proposal {
    pub fund_id: u32,
    pub description: Symbol,
    pub amount: i128,
    pub recipient: Address,
    pub votes: u32,
    pub executed: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct VoteInfo {
    pub voters: Map<Address, bool>,
}

// =====================
// 🔑 Storage Keys
// =====================

#[contracttype]
pub enum DataKey {
    FundCount,
    ProposalCount,
    Fund(u32),
    Proposal(u32),
    Votes(u32),
}

// =====================
// 🚀 Contract
// =====================

#[contract]
pub struct MaintenanceFundContract;

#[contractimpl]
impl MaintenanceFundContract {

    // =====================
    // 🏗 Create Fund
    // =====================
    pub fn create_fund(env: Env, creator: Address, name: Symbol) -> u32 {
        creator.require_auth();

        let mut count: u32 = env.storage().instance()
            .get(&DataKey::FundCount)
            .unwrap_or(0);

        count += 1;

        let fund = Fund {
            creator,
            name,
            balance: 0,
        };

        env.storage().instance().set(&DataKey::Fund(count), &fund);
        env.storage().instance().set(&DataKey::FundCount, &count);

        count
    }

    // =====================
    // 💰 Contribute
    // =====================
    pub fn contribute(env: Env, fund_id: u32, from: Address, amount: i128) {
        from.require_auth();

        if amount <= 0 {
            panic!("Invalid amount");
        }

        let mut fund: Fund = env.storage().instance()
            .get(&DataKey::Fund(fund_id))
            .expect("Fund not found");

        fund.balance += amount;

        env.storage().instance().set(&DataKey::Fund(fund_id), &fund);
    }

    // =====================
    // 🧾 Create Proposal
    // =====================
    pub fn create_proposal(
        env: Env,
        fund_id: u32,
        description: Symbol,
        amount: i128,
        recipient: Address,
    ) -> u32 {

        if amount <= 0 {
            panic!("Invalid amount");
        }

        let fund: Fund = env.storage().instance()
            .get(&DataKey::Fund(fund_id))
            .expect("Fund not found");

        let mut count: u32 = env.storage().instance()
            .get(&DataKey::ProposalCount)
            .unwrap_or(0);

        count += 1;

        let proposal = Proposal {
            fund_id,
            description,
            amount,
            recipient,
            votes: 0,
            executed: false,
        };

        // Initialize vote tracking
        let vote_info = VoteInfo {
            voters: Map::new(&env),
        };

        env.storage().instance().set(&DataKey::Proposal(count), &proposal);
        env.storage().instance().set(&DataKey::Votes(count), &vote_info);
        env.storage().instance().set(&DataKey::ProposalCount, &count);

        count
    }

    // =====================
    // 🗳 Vote (1 vote per address)
    // =====================
    pub fn vote(env: Env, proposal_id: u32, voter: Address) {
        voter.require_auth();

        let mut proposal: Proposal = env.storage().instance()
            .get(&DataKey::Proposal(proposal_id))
            .expect("Proposal not found");

        if proposal.executed {
            panic!("Already executed");
        }

        let mut vote_info: VoteInfo = env.storage().instance()
            .get(&DataKey::Votes(proposal_id))
            .expect("Vote info missing");

        // Prevent double voting
        if vote_info.voters.contains_key(voter.clone()) {
            panic!("Already voted");
        }

        vote_info.voters.set(voter, true);
        proposal.votes += 1;

        env.storage().instance().set(&DataKey::Votes(proposal_id), &vote_info);
        env.storage().instance().set(&DataKey::Proposal(proposal_id), &proposal);
    }

    // =====================
    // 💸 Execute Proposal
    // =====================
    pub fn execute(env: Env, proposal_id: u32) {

        let mut proposal: Proposal = env.storage().instance()
            .get(&DataKey::Proposal(proposal_id))
            .expect("Proposal not found");

        if proposal.executed {
            panic!("Already executed");
        }

        // Simple threshold (can be improved later)
        if proposal.votes < 3 {
            panic!("Not enough votes");
        }

        let mut fund: Fund = env.storage().instance()
            .get(&DataKey::Fund(proposal.fund_id))
            .expect("Fund not found");

        if fund.balance < proposal.amount {
            panic!("Insufficient funds");
        }

        fund.balance -= proposal.amount;
        proposal.executed = true;

        // NOTE: No real token transfer yet (add later with token interface)

        env.storage().instance().set(&DataKey::Fund(proposal.fund_id), &fund);
        env.storage().instance().set(&DataKey::Proposal(proposal_id), &proposal);
    }

    // =====================
    // 📊 View Functions
    // =====================

    pub fn get_fund(env: Env, fund_id: u32) -> Fund {
        env.storage().instance()
            .get(&DataKey::Fund(fund_id))
            .expect("Fund not found")
    }

    pub fn get_proposal(env: Env, proposal_id: u32) -> Proposal {
        env.storage().instance()
            .get(&DataKey::Proposal(proposal_id))
            .expect("Proposal not found")
    }
}