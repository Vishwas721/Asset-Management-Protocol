#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, Map, Vec};

#[derive(Clone, Copy, PartialEq, Eq)]
#[contracttype]
pub enum Role {
    Admin,
    Manager,
    Auditor,
    Client,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Admin,
    UserRoles(Address),      // user address -> Vec<Role>
    ManagerClients(Address), // manager address -> Vec<client addresses>
    ClientManager(Address),  // client address -> manager address
    Initialized,
}

#[derive(Clone)]
#[contracttype]
pub struct ManagerInfo {
    pub address: Address,
    pub name: soroban_sdk::String,
    pub registered_at: u64,
    pub active: bool,
}

#[contract]
pub struct AccessControl;

#[contractimpl]
impl AccessControl {
    /// Initialize the access control contract
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Initialized) {
            panic!("Already initialized");
        }

        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        
        // Grant admin role
        let mut roles = Vec::new(&env);
        roles.push_back(Role::Admin);
        env.storage().persistent().set(&DataKey::UserRoles(admin), &roles);
        
        env.storage().instance().set(&DataKey::Initialized, &true);
    }

    /// Grant a role to a user
    pub fn grant_role(env: Env, user: Address, role: Role) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        let key = DataKey::UserRoles(user.clone());
        let mut roles: Vec<Role> = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| Vec::new(&env));

        // Check if role already exists
        for i in 0..roles.len() {
            if roles.get(i).unwrap() == role {
                return; // Role already granted
            }
        }

        roles.push_back(role);
        env.storage().persistent().set(&key, &roles);

        env.events().publish((symbol_short!("grant"), user), role);
    }

    /// Revoke a role from a user
    pub fn revoke_role(env: Env, user: Address, role: Role) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        let key = DataKey::UserRoles(user.clone());
        let mut roles: Vec<Role> = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| Vec::new(&env));

        // Find and remove the role
        let mut new_roles = Vec::new(&env);
        for i in 0..roles.len() {
            let current_role = roles.get(i).unwrap();
            if current_role != role {
                new_roles.push_back(current_role);
            }
        }

        env.storage().persistent().set(&key, &new_roles);

        env.events().publish((symbol_short!("revoke"), user), role);
    }

    /// Check if a user has a specific role
    pub fn has_role(env: Env, user: Address, role: Role) -> bool {
        let key = DataKey::UserRoles(user);
        let roles: Vec<Role> = env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| Vec::new(&env));

        for i in 0..roles.len() {
            if roles.get(i).unwrap() == role {
                return true;
            }
        }
        false
    }

    /// Assign a manager to a client
    pub fn assign_manager(env: Env, manager: Address, client: Address) {
        let admin: Address = env.storage().instance()
            .get(&DataKey::Admin)
            .unwrap_or_else(|| panic!("Not initialized"));
        admin.require_auth();

        // Verify manager has Manager role
        if !Self::has_role(env.clone(), manager.clone(), Role::Manager) {
            panic!("User is not a manager");
        }

        // Store manager-client relationship
        let manager_key = DataKey::ManagerClients(manager.clone());
        let mut clients: Vec<Address> = env.storage().persistent()
            .get(&manager_key)
            .unwrap_or_else(|| Vec::new(&env));
        
        clients.push_back(client.clone());
        env.storage().persistent().set(&manager_key, &clients);

        // Store client-manager relationship
        let client_key = DataKey::ClientManager(client.clone());
        env.storage().persistent().set(&client_key, &manager);

        env.events().publish(
            (symbol_short!("assign"), manager),
            client,
        );
    }

    /// Get the manager for a client
    pub fn get_manager(env: Env, client: Address) -> Address {
        let key = DataKey::ClientManager(client);
        env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| panic!("No manager assigned"))
    }

    /// Get all clients for a manager
    pub fn get_clients(env: Env, manager: Address) -> Vec<Address> {
        let key = DataKey::ManagerClients(manager);
        env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Get all roles for a user
    pub fn get_roles(env: Env, user: Address) -> Vec<Role> {
        let key = DataKey::UserRoles(user);
        env.storage().persistent()
            .get(&key)
            .unwrap_or_else(|| Vec::new(&env))
    }

    /// Check if a manager is authorized to manage a client
    pub fn is_authorized(env: Env, manager: Address, client: Address) -> bool {
        let key = DataKey::ClientManager(client);
        let assigned_manager: Option<Address> = env.storage().persistent().get(&key);
        
        match assigned_manager {
            Some(m) => m == manager && Self::has_role(env, manager, Role::Manager),
            None => false,
        }
    }
}

mod test;
