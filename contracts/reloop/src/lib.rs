#![no_std]

use soroban_sdk::{
    contract, contracterror, contractevent, contractimpl, contracttype, Address, BytesN, Env,
    String, Vec,
};

const MAX_REPAIRS: u32 = 50;

// Renew storage entries when their remaining TTL falls below this threshold.
const TTL_THRESHOLD: u32 = 100_000;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    Unauthorized = 3,
    ProductExists = 4,
    ProductNotFound = 5,
    IssuerNotRegistered = 6,
    TechnicianNotRegistered = 7,
    RepairLimitReached = 8,
    InvalidWarranty = 9,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Product {
    pub id: String,
    pub name: String,
    pub category: String,
    pub manufacturer: String,
    pub serial_hash: BytesN<32>,
    pub owner: Address,
    pub issuer: Address,
    pub registered_at: u64,
    pub warranty_expires_at: u64,
    pub repair_count: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RepairRecord {
    pub technician: Address,
    pub summary: String,
    pub parts_hash: BytesN<32>,
    pub recorded_at: u64,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Admin,
    Issuer(Address),
    Technician(Address),
    Product(String),
    Repairs(String),
}

#[contractevent]
pub struct Initialized {
    #[topic]
    pub admin: Address,
}

#[contractevent]
pub struct IssuerUpdated {
    #[topic]
    pub issuer: Address,
    pub enabled: bool,
}

#[contractevent]
pub struct TechnicianUpdated {
    #[topic]
    pub technician: Address,
    pub enabled: bool,
}

#[contractevent]
pub struct ProductRegistered {
    #[topic]
    pub id: String,
    pub owner: Address,
    pub issuer: Address,
}

#[contractevent]
pub struct OwnershipTransferred {
    #[topic]
    pub id: String,
    pub new_owner: Address,
}

#[contractevent]
pub struct RepairRecorded {
    #[topic]
    pub id: String,
    pub technician: Address,
    pub repair_count: u32,
}

#[contractevent]
pub struct WarrantyExtended {
    #[topic]
    pub id: String,
    pub new_expiry: u64,
}

/// Extend the TTL of an existing persistent storage entry.
fn extend_persistent_ttl(env: &Env, key: &DataKey) {
    let extend_to = env.storage().max_ttl();

    if env.storage().persistent().has(key) {
        env.storage()
            .persistent()
            .extend_ttl(key, TTL_THRESHOLD, extend_to);
    }
}

#[contract]
pub struct ReLoop;

#[contractimpl]
impl ReLoop {
    /// Extend the contract instance and executable code TTL.
    fn extend_instance_ttl(env: &Env) {
        let extend_to = env.storage().max_ttl();

        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD, extend_to);
    }

    /// One-time initialization. The deployer supplies the administrative address.
    pub fn initialize(env: Env, admin: Address) -> Result<(), Error> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(Error::AlreadyInitialized);
        }

        admin.require_auth();

        Self::extend_instance_ttl(&env);

        env.storage().instance().set(&DataKey::Admin, &admin);

        Initialized { admin }.publish(&env);

        Ok(())
    }

    pub fn admin(env: Env) -> Result<Address, Error> {
        Self::extend_instance_ttl(&env);

        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(Error::NotInitialized)
    }

    /// Only the contract administrator can authorize product issuers.
    pub fn set_issuer(env: Env, issuer: Address, enabled: bool) -> Result<(), Error> {
        Self::extend_instance_ttl(&env);
        let admin = Self::admin(env.clone())?;
        admin.require_auth();

        let key = DataKey::Issuer(issuer.clone());

        env.storage().persistent().set(&key, &enabled);

        extend_persistent_ttl(&env, &key);

        IssuerUpdated { issuer, enabled }.publish(&env);

        Ok(())
    }

    /// Only the administrator can authorize repair technicians.
    pub fn set_technician(env: Env, technician: Address, enabled: bool) -> Result<(), Error> {
        Self::extend_instance_ttl(&env);
        let admin = Self::admin(env.clone())?;
        admin.require_auth();

        let key = DataKey::Technician(technician.clone());

        env.storage().persistent().set(&key, &enabled);

        extend_persistent_ttl(&env, &key);

        TechnicianUpdated {
            technician,
            enabled,
        }
        .publish(&env);

        Ok(())
    }

    pub fn is_issuer(env: Env, issuer: Address) -> bool {
        Self::extend_instance_ttl(&env);
        let key = DataKey::Issuer(issuer);

        extend_persistent_ttl(&env, &key);

        env.storage().persistent().get(&key).unwrap_or(false)
    }

    pub fn is_technician(env: Env, technician: Address) -> bool {
        Self::extend_instance_ttl(&env);
        let key = DataKey::Technician(technician);

        extend_persistent_ttl(&env, &key);

        env.storage().persistent().get(&key).unwrap_or(false)
    }

    /// An authorized issuer registers the product and its first warranty period.
    /// Multiple arguments are intentional because they form the public Soroban contract interface.
    #[allow(clippy::too_many_arguments)]
    pub fn register_product(
        env: Env,
        issuer: Address,
        owner: Address,
        id: String,
        name: String,
        category: String,
        manufacturer: String,
        serial_hash: BytesN<32>,
        warranty_expires_at: u64,
    ) -> Result<(), Error> {
        Self::extend_instance_ttl(&env);
        issuer.require_auth();
        if !Self::is_issuer(env.clone(), issuer.clone()) {
            return Err(Error::IssuerNotRegistered);
        }
        if warranty_expires_at <= env.ledger().timestamp() {
            return Err(Error::InvalidWarranty);
        }
        let key = DataKey::Product(id.clone());
        if env.storage().persistent().has(&key) {
            return Err(Error::ProductExists);
        }
        let product = Product {
            id: id.clone(),
            name,
            category,
            manufacturer,
            serial_hash,
            owner: owner.clone(),
            issuer: issuer.clone(),
            registered_at: env.ledger().timestamp(),
            warranty_expires_at,
            repair_count: 0,
        };
        env.storage().persistent().set(&key, &product);
        extend_persistent_ttl(&env, &key);

        let repairs_key = DataKey::Repairs(id.clone());
        env.storage()
            .persistent()
            .set(&repairs_key, &Vec::<RepairRecord>::new(&env));
        extend_persistent_ttl(&env, &repairs_key);
        ProductRegistered { id, owner, issuer }.publish(&env);
        Ok(())
    }

    pub fn get_product(env: Env, id: String) -> Result<Product, Error> {
        Self::extend_instance_ttl(&env);
        let key = DataKey::Product(id);

        extend_persistent_ttl(&env, &key);

        env.storage()
            .persistent()
            .get(&key)
            .ok_or(Error::ProductNotFound)
    }

    /// Current owner must authorize transfers. History remains attached to the product ID.
    pub fn transfer_ownership(env: Env, id: String, new_owner: Address) -> Result<(), Error> {
        Self::extend_instance_ttl(&env);
        let mut product = Self::get_product(env.clone(), id.clone())?;
        product.owner.require_auth();
        product.owner = new_owner.clone();
        env.storage()
            .persistent()
            .set(&DataKey::Product(id.clone()), &product);
        OwnershipTransferred { id, new_owner }.publish(&env);
        Ok(())
    }

    /// An authorized technician appends a repair. Records are append-only and bounded.
    pub fn record_repair(
        env: Env,
        id: String,
        technician: Address,
        summary: String,
        parts_hash: BytesN<32>,
    ) -> Result<(), Error> {
        Self::extend_instance_ttl(&env);
        technician.require_auth();
        if !Self::is_technician(env.clone(), technician.clone()) {
            return Err(Error::TechnicianNotRegistered);
        }
        let mut product = Self::get_product(env.clone(), id.clone())?;
        let repairs_key = DataKey::Repairs(id.clone());

        extend_persistent_ttl(&env, &repairs_key);

        let mut repairs: Vec<RepairRecord> = env
            .storage()
            .persistent()
            .get(&repairs_key)
            .unwrap_or(Vec::new(&env));
        if repairs.len() >= MAX_REPAIRS {
            return Err(Error::RepairLimitReached);
        }
        let record = RepairRecord {
            technician: technician.clone(),
            summary,
            parts_hash,
            recorded_at: env.ledger().timestamp(),
        };
        repairs.push_back(record);
        product.repair_count += 1;
        env.storage().persistent().set(&repairs_key, &repairs);

        extend_persistent_ttl(&env, &repairs_key);
        env.storage()
            .persistent()
            .set(&DataKey::Product(id.clone()), &product);
        RepairRecorded {
            id,
            technician,
            repair_count: product.repair_count,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_repair_history(env: Env, id: String) -> Result<Vec<RepairRecord>, Error> {
        Self::extend_instance_ttl(&env);
        let _ = Self::get_product(env.clone(), id.clone())?;

        let key = DataKey::Repairs(id);

        extend_persistent_ttl(&env, &key);

        Ok(env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(Vec::new(&env)))
    }

    pub fn warranty_status(env: Env, id: String) -> Result<bool, Error> {
        Self::extend_instance_ttl(&env);
        let product = Self::get_product(env.clone(), id)?;
        Ok(env.ledger().timestamp() <= product.warranty_expires_at)
    }

    /// Warranty extensions are controlled by the original issuer, not by a client API.
    pub fn extend_warranty(
        env: Env,
        id: String,
        issuer: Address,
        new_expiry: u64,
    ) -> Result<(), Error> {
        Self::extend_instance_ttl(&env);
        issuer.require_auth();
        let mut product = Self::get_product(env.clone(), id.clone())?;
        if product.issuer != issuer {
            return Err(Error::Unauthorized);
        }
        if new_expiry <= product.warranty_expires_at {
            return Err(Error::InvalidWarranty);
        }
        product.warranty_expires_at = new_expiry;
        env.storage()
            .persistent()
            .set(&DataKey::Product(id.clone()), &product);
        WarrantyExtended { id, new_expiry }.publish(&env);
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::{
            storage::{Instance as _, Persistent as _},
            Address as _, AuthorizedFunction, AuthorizedInvocation, Ledger as _,
        },
        Env, IntoVal, Symbol,
    };

    #[test]
    fn issuer_registers_and_owner_transfers_product() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);
        let buyer = Address::generate(&env);
        client.initialize(&admin);
        client.set_issuer(&issuer, &true);
        let id = String::from_str(&env, "RL-001");
        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Laptop"),
            &String::from_str(&env, "Computer"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[7; 32]),
            &(env.ledger().timestamp() + 86400),
        );
        assert_eq!(client.get_product(&id).owner, owner);
        client.transfer_ownership(&id, &buyer);
        assert_eq!(client.get_product(&id).owner, buyer);
    }

    #[test]
    fn authorized_technician_appends_repair() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);
        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let tech = Address::generate(&env);
        let owner = Address::generate(&env);
        client.initialize(&admin);
        client.set_issuer(&issuer, &true);
        client.set_technician(&tech, &true);
        let id = String::from_str(&env, "RL-002");
        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Phone"),
            &String::from_str(&env, "Mobile"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[8; 32]),
            &(env.ledger().timestamp() + 100),
        );
        client.record_repair(
            &id,
            &tech,
            &String::from_str(&env, "Replaced charging port"),
            &BytesN::from_array(&env, &[9; 32]),
        );
        assert_eq!(client.get_repair_history(&id).len(), 1);
        assert_eq!(client.get_product(&id).repair_count, 1);
    }

    #[test]
    fn unregistered_issuer_cannot_register_product() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let unregistered_issuer = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);

        let id = String::from_str(&env, "RL-003");

        let result = client.try_register_product(
            &unregistered_issuer,
            &owner,
            &id,
            &String::from_str(&env, "Tablet"),
            &String::from_str(&env, "Electronics"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[10; 32]),
            &(env.ledger().timestamp() + 86400),
        );

        assert!(matches!(result, Err(Ok(Error::IssuerNotRegistered))));
    }

    #[test]
    fn unregistered_technician_cannot_record_repair() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);
        let unregistered_technician = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-004");

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Laptop"),
            &String::from_str(&env, "Computer"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[11; 32]),
            &(env.ledger().timestamp() + 86400),
        );

        let result = client.try_record_repair(
            &id,
            &unregistered_technician,
            &String::from_str(&env, "Replaced keyboard"),
            &BytesN::from_array(&env, &[12; 32]),
        );

        assert!(matches!(result, Err(Ok(Error::TechnicianNotRegistered))));
    }
    #[test]
    fn unrelated_issuer_cannot_extend_warranty() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let unrelated_issuer = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-003");
        let current_expiry = env.ledger().timestamp() + 100;

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Tablet"),
            &String::from_str(&env, "Electronics"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[10; 32]),
            &current_expiry,
        );

        let result = client.try_extend_warranty(&id, &unrelated_issuer, &(current_expiry + 200));

        assert!(matches!(result, Err(Ok(Error::Unauthorized))));
    }
    #[test]
    fn issuer_cannot_shorten_or_repeat_warranty_expiry() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-004");
        let current_expiry = env.ledger().timestamp() + 100;

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Smartwatch"),
            &String::from_str(&env, "Electronics"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[11; 32]),
            &current_expiry,
        );

        // Attempt to extend to the existing expiry.
        let same_expiry = client.try_extend_warranty(&id, &issuer, &current_expiry);

        assert!(matches!(same_expiry, Err(Ok(Error::InvalidWarranty))));

        // Attempt to shorten the warranty.
        let shorter_expiry = client.try_extend_warranty(&id, &issuer, &(current_expiry - 50));

        assert!(matches!(shorter_expiry, Err(Ok(Error::InvalidWarranty))));

        // Confirm the original warranty remains unchanged.
        assert_eq!(client.get_product(&id).warranty_expires_at, current_expiry);
    }
    #[test]
    fn ownership_transfer_requires_current_owner_authorization() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);
        let buyer = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-005");

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Laptop"),
            &String::from_str(&env, "Computer"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[12; 32]),
            &(env.ledger().timestamp() + 86400),
        );

        client.transfer_ownership(&id, &buyer);

        assert_eq!(
            env.auths(),
            [(
                owner.clone(),
                AuthorizedInvocation {
                    function: AuthorizedFunction::Contract((
                        contract_id.clone(),
                        Symbol::new(&env, "transfer_ownership"),
                        (&id, &buyer).into_val(&env),
                    )),
                    sub_invocations: [].into(),
                },
            )]
        );
    }
    #[test]
    fn ownership_transfer_fails_without_owner_authorization() {
        let env = Env::default();

        // Temporarily authorize setup operations.
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);
        let buyer = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-006");

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Laptop"),
            &String::from_str(&env, "Computer"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[13; 32]),
            &(env.ledger().timestamp() + 86400),
        );

        // Disable mocked authorization.
        env.set_auths(&[]);

        // Attempt transfer without providing the owner's authorization.
        let result = client.try_transfer_ownership(&id, &buyer);

        // The invocation must fail.
        assert!(result.is_err());

        // Confirm ownership was not changed.
        assert_eq!(client.get_product(&id).owner, owner);
    }
    #[test]
    fn get_product_renews_persistent_ttl() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-TTL-001");

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Laptop"),
            &String::from_str(&env, "Computer"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[20; 32]),
            &(env.ledger().timestamp() + 86400),
        );

        let product_key = DataKey::Product(id.clone());

        // Read the initial TTL of the product entry.
        let initial_ttl = env.as_contract(&contract_id, || {
            env.storage().persistent().get_ttl(&product_key)
        });

        assert!(initial_ttl > TTL_THRESHOLD);

        // Advance the ledger until the remaining TTL is below our threshold.
        let ledgers_to_advance = initial_ttl - (TTL_THRESHOLD - 1);

        env.ledger()
            .set_sequence_number(env.ledger().sequence() + ledgers_to_advance);

        let ttl_before = env.as_contract(&contract_id, || {
            env.storage().persistent().get_ttl(&product_key)
        });

        assert_eq!(ttl_before, TTL_THRESHOLD - 1);

        // Calling get_product should renew the product entry's TTL.
        client.get_product(&id);

        let ttl_after = env.as_contract(&contract_id, || {
            env.storage().persistent().get_ttl(&product_key)
        });

        assert!(ttl_after > ttl_before);
        assert!(ttl_after >= TTL_THRESHOLD);
    }
    #[test]
    fn get_repair_history_renews_persistent_ttl() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-TTL-002");

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Laptop"),
            &String::from_str(&env, "Computer"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[21; 32]),
            &(env.ledger().timestamp() + 86400),
        );

        let repairs_key = DataKey::Repairs(id.clone());

        let initial_ttl = env.as_contract(&contract_id, || {
            env.storage().persistent().get_ttl(&repairs_key)
        });

        assert!(initial_ttl > TTL_THRESHOLD);

        let ledgers_to_advance = initial_ttl - (TTL_THRESHOLD - 1);

        env.ledger()
            .set_sequence_number(env.ledger().sequence() + ledgers_to_advance);

        let ttl_before = env.as_contract(&contract_id, || {
            env.storage().persistent().get_ttl(&repairs_key)
        });

        assert_eq!(ttl_before, TTL_THRESHOLD - 1);

        client.get_repair_history(&id);

        let ttl_after = env.as_contract(&contract_id, || {
            env.storage().persistent().get_ttl(&repairs_key)
        });

        assert!(ttl_after > ttl_before);
        assert!(ttl_after >= TTL_THRESHOLD);
    }
    #[test]
    fn contract_invocation_renews_instance_ttl() {
        let env = Env::default();
        env.mock_all_auths();

        let contract_id = env.register(ReLoop, ());
        let client = ReLoopClient::new(&env, &contract_id);

        let admin = Address::generate(&env);
        let issuer = Address::generate(&env);
        let owner = Address::generate(&env);

        client.initialize(&admin);
        client.set_issuer(&issuer, &true);

        let id = String::from_str(&env, "RL-TTL-003");

        client.register_product(
            &issuer,
            &owner,
            &id,
            &String::from_str(&env, "Laptop"),
            &String::from_str(&env, "Computer"),
            &String::from_str(&env, "Maker"),
            &BytesN::from_array(&env, &[22; 32]),
            &(env.ledger().timestamp() + 86400),
        );

        // Read the contract instance's initial TTL.
        let initial_ttl = env.as_contract(&contract_id, || env.storage().instance().get_ttl());

        assert!(initial_ttl > TTL_THRESHOLD);

        // Advance the ledger until the TTL is below the threshold.
        let ledgers_to_advance = initial_ttl - (TTL_THRESHOLD - 1);

        env.ledger()
            .set_sequence_number(env.ledger().sequence() + ledgers_to_advance);

        let ttl_before = env.as_contract(&contract_id, || env.storage().instance().get_ttl());

        assert_eq!(ttl_before, TTL_THRESHOLD - 1);

        // Invoke the contract. This should renew its instance TTL.
        client.get_product(&id);

        let ttl_after = env.as_contract(&contract_id, || env.storage().instance().get_ttl());

        assert!(ttl_after > ttl_before);
        assert!(ttl_after >= TTL_THRESHOLD);
    }
}
