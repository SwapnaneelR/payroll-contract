#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype, token, Address, Env, Map, Symbol, Vec, symbol_short,
};

// ─── Storage Keys ────────────────────────────────────────────────────────────

const ADMIN: Symbol      = symbol_short!("ADMIN");
const EMPLOYEES: Symbol  = symbol_short!("EMPLOYS");
const PAYPERIOD: Symbol  = symbol_short!("PAYPERIOD");

// ─── Data Types ──────────────────────────────────────────────────────────────

#[contracttype]
#[derive(Clone, Debug)]
pub struct Employee {
    pub address: Address,
    pub salary:  i128,     // in stroops (1 XLM = 10_000_000 stroops)
    pub active:  bool,
    pub last_paid: u64,    // ledger timestamp of last payment
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PayrollInfo {
    pub token:       Address,  // the payment token contract (e.g. XLM, USDC)
    pub pay_interval: u64,     // seconds between pay cycles
    pub total_disbursed: i128,
}

// ─── Events ──────────────────────────────────────────────────────────────────

#[contracttype]
pub enum PayrollEvent {
    EmployeeAdded(Address),
    EmployeeRemoved(Address),
    PaymentSent(Address, i128),
    BulkPayrollRun(u32),       // number of employees paid
}

// ─── Contract ────────────────────────────────────────────────────────────────

#[contract]
pub struct PayrollContract;

#[contractimpl]
impl PayrollContract {
    // ── Initialization ────────────────────────────────────────────────────

    /// Deploy and initialise the payroll contract.
    /// `pay_interval` – seconds between pay runs (e.g. 2_592_000 = 30 days).
    pub fn initialize(
        env:          Env,
        admin:        Address,
        token:        Address,
        pay_interval: u64,
    ) {
        // Prevent re-initialization
        if env.storage().instance().has(&ADMIN) {
            panic!("already initialized");
        }

        admin.require_auth();

        env.storage().instance().set(&ADMIN, &admin);

        let info = PayrollInfo {
            token,
            pay_interval,
            total_disbursed: 0,
        };
        env.storage().instance().set(&PAYPERIOD, &info);

        // Initialise empty employee map
        let employees: Map<Address, Employee> = Map::new(&env);
        env.storage().instance().set(&EMPLOYEES, &employees);
    }

    // ── Employee Management ───────────────────────────────────────────────

    /// Add a new employee with a fixed salary per pay cycle.
    pub fn add_employee(env: Env, caller: Address, employee: Address, salary: i128) {
        Self::require_admin(&env, &caller);
        caller.require_auth();

        assert!(salary > 0, "salary must be positive");

        let mut employees: Map<Address, Employee> = env
            .storage()
            .instance()
            .get(&EMPLOYEES)
            .unwrap_or(Map::new(&env));

        let emp = Employee {
            address:   employee.clone(),
            salary,
            active:    true,
            last_paid: 0,
        };
        employees.set(employee.clone(), emp);
        env.storage().instance().set(&EMPLOYEES, &employees);

        env.events()
            .publish((symbol_short!("emp_add"),), employee);
    }

    /// Update an existing employee's salary.
    pub fn update_salary(env: Env, caller: Address, employee: Address, new_salary: i128) {
        Self::require_admin(&env, &caller);
        caller.require_auth();

        assert!(new_salary > 0, "salary must be positive");

        let mut employees: Map<Address, Employee> = env
            .storage()
            .instance()
            .get(&EMPLOYEES)
            .expect("not initialized");

        let mut emp = employees.get(employee.clone()).expect("employee not found");
        emp.salary = new_salary;
        employees.set(employee, emp);
        env.storage().instance().set(&EMPLOYEES, &employees);
    }

    /// Deactivate an employee (stops future payments without removing records).
    pub fn deactivate_employee(env: Env, caller: Address, employee: Address) {
        Self::require_admin(&env, &caller);
        caller.require_auth();

        let mut employees: Map<Address, Employee> = env
            .storage()
            .instance()
            .get(&EMPLOYEES)
            .expect("not initialized");

        let mut emp = employees.get(employee.clone()).expect("employee not found");
        emp.active = false;
        employees.set(employee.clone(), emp);
        env.storage().instance().set(&EMPLOYEES, &employees);

        env.events()
            .publish((symbol_short!("emp_del"),), employee);
    }

    // ── Payment Execution ─────────────────────────────────────────────────

    /// Pay a single employee immediately (admin only).
    pub fn pay_employee(env: Env, caller: Address, employee: Address) {
        Self::require_admin(&env, &caller);
        caller.require_auth();

        let info: PayrollInfo = env
            .storage()
            .instance()
            .get(&PAYPERIOD)
            .expect("not initialized");

        let mut employees: Map<Address, Employee> = env
            .storage()
            .instance()
            .get(&EMPLOYEES)
            .expect("not initialized");

        let mut emp = employees.get(employee.clone()).expect("employee not found");
        assert!(emp.active, "employee is not active");

        // Transfer tokens from contract to employee
        let token_client = token::Client::new(&env, &info.token);
        token_client.transfer(
            &env.current_contract_address(),
            &emp.address,
            &emp.salary,
        );

        let now = env.ledger().timestamp();
        emp.last_paid = now;
        employees.set(employee.clone(), emp.clone());
        env.storage().instance().set(&EMPLOYEES, &employees);

        // Update totals
        let mut updated_info = info;
        updated_info.total_disbursed += emp.salary;
        env.storage().instance().set(&PAYPERIOD, &updated_info);

        env.events()
            .publish((symbol_short!("pay_sent"),), (employee, emp.salary));
    }

    /// Run payroll for ALL active employees who are due payment.
    /// Anyone can call this, but only eligible employees get paid.
    pub fn run_payroll(env: Env) -> u32 {
        let info: PayrollInfo = env
            .storage()
            .instance()
            .get(&PAYPERIOD)
            .expect("not initialized");

        let mut employees: Map<Address, Employee> = env
            .storage()
            .instance()
            .get(&EMPLOYEES)
            .expect("not initialized");

        let token_client = token::Client::new(&env, &info.token);
        let now          = env.ledger().timestamp();
        let mut paid     = 0u32;
        let mut total    = 0i128;

        let keys: Vec<Address> = employees.keys();
        for key in keys.iter() {
            let mut emp = employees.get(key.clone()).unwrap();

            if !emp.active {
                continue;
            }

            let due_at = emp.last_paid + info.pay_interval;
            if now < due_at {
                continue; // not yet due
            }

            token_client.transfer(
                &env.current_contract_address(),
                &emp.address,
                &emp.salary,
            );

            emp.last_paid = now;
            employees.set(key, emp.clone());
            total += emp.salary;
            paid  += 1;
        }

        if paid > 0 {
            env.storage().instance().set(&EMPLOYEES, &employees);

            let mut updated_info = info;
            updated_info.total_disbursed += total;
            env.storage().instance().set(&PAYPERIOD, &updated_info);

            env.events()
                .publish((symbol_short!("bulk_pay"),), paid);
        }

        paid
    }

    // ── Funding ───────────────────────────────────────────────────────────

    /// Deposit tokens into the contract so it can pay employees.
    /// The caller must approve the token transfer beforehand.
    pub fn fund(env: Env, from: Address, amount: i128) {
        from.require_auth();

        assert!(amount > 0, "amount must be positive");

        let info: PayrollInfo = env
            .storage()
            .instance()
            .get(&PAYPERIOD)
            .expect("not initialized");

        let token_client = token::Client::new(&env, &info.token);
        token_client.transfer(&from, &env.current_contract_address(), &amount);
    }

    // ── Views ─────────────────────────────────────────────────────────────

    /// Return details of a specific employee.
    pub fn get_employee(env: Env, employee: Address) -> Employee {
        let employees: Map<Address, Employee> = env
            .storage()
            .instance()
            .get(&EMPLOYEES)
            .expect("not initialized");

        employees.get(employee).expect("employee not found")
    }

    /// Return global payroll configuration and stats.
    pub fn get_info(env: Env) -> PayrollInfo {
        env.storage()
            .instance()
            .get(&PAYPERIOD)
            .expect("not initialized")
    }

    /// Return current token balance held by the contract.
    pub fn get_balance(env: Env) -> i128 {
        let info: PayrollInfo = env
            .storage()
            .instance()
            .get(&PAYPERIOD)
            .expect("not initialized");

        let token_client = token::Client::new(&env, &info.token);
        token_client.balance(&env.current_contract_address())
    }

    /// Return total amount ever disbursed by this contract.
    pub fn get_total_disbursed(env: Env) -> i128 {
        let info: PayrollInfo = env
            .storage()
            .instance()
            .get(&PAYPERIOD)
            .expect("not initialized");

        info.total_disbursed
    }

    // ── Admin Transfer ────────────────────────────────────────────────────

    /// Transfer admin role to a new address.
    pub fn transfer_admin(env: Env, caller: Address, new_admin: Address) {
        Self::require_admin(&env, &caller);
        caller.require_auth();
        new_admin.require_auth();
        env.storage().instance().set(&ADMIN, &new_admin);
    }

    // ── Internal Helpers ──────────────────────────────────────────────────

    fn require_admin(env: &Env, caller: &Address) {
        let admin: Address = env
            .storage()
            .instance()
            .get(&ADMIN)
            .expect("not initialized");
        assert_eq!(admin, *caller, "caller is not the admin");
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod test {
    use super::*;
    use soroban_sdk::{
        testutils::{Address as _, Ledger, LedgerInfo},
        token::{Client as TokenClient, StellarAssetClient},
        Env,
    };

    fn setup() -> (Env, Address, Address, Address, PayrollContractClient<'static>) {
        let env   = Env::default();
        env.mock_all_auths();

        let admin    = Address::generate(&env);
        let employee = Address::generate(&env);

        // Deploy a test token (Stellar Asset Contract)
        let token_id     = env.register_stellar_asset_contract(admin.clone());
        let token_sac    = StellarAssetClient::new(&env, &token_id);
        let token_client = TokenClient::new(&env, &token_id);

        // Mint tokens to admin so they can fund the contract
        token_sac.mint(&admin, &1_000_000_000);

        // Deploy payroll contract
        let contract_id = env.register_contract(None, PayrollContract);
        let client      = PayrollContractClient::new(&env, &contract_id);

        // 30-day interval in seconds
        client.initialize(&admin, &token_id, &2_592_000);

        // Fund the contract
        token_client.approve(&admin, &contract_id, &500_000_000, &999_999);
        client.fund(&admin, &500_000_000);

        (env, admin, employee, contract_id, client)
    }

    #[test]
    fn test_add_and_pay_employee() {
        let (env, admin, employee, _contract_id, client) = setup();

        // Monthly salary: 100 XLM
        let salary = 100 * 10_000_000_i128; // 100 XLM in stroops

        client.add_employee(&admin, &employee, &salary);

        let emp = client.get_employee(&employee);
        assert_eq!(emp.salary, salary);
        assert!(emp.active);

        // Advance ledger time past the pay interval
        env.ledger().set(LedgerInfo {
            timestamp: 2_592_001,
            ..env.ledger().get()
        });

        let paid_count = client.run_payroll();
        assert_eq!(paid_count, 1);

        let total = client.get_total_disbursed();
        assert_eq!(total, salary);
    }

    #[test]
    fn test_deactivate_employee() {
        let (_env, admin, employee, _contract_id, client) = setup();

        client.add_employee(&admin, &employee, &50_000_000);
        client.deactivate_employee(&admin, &employee);

        let emp = client.get_employee(&employee);
        assert!(!emp.active);
    }

    #[test]
    fn test_update_salary() {
        let (_env, admin, employee, _contract_id, client) = setup();

        client.add_employee(&admin, &employee, &50_000_000);
        client.update_salary(&admin, &employee, &200_000_000);

        let emp = client.get_employee(&employee);
        assert_eq!(emp.salary, 200_000_000);
    }

    #[test]
    #[should_panic(expected = "caller is not the admin")]
    fn test_non_admin_cannot_add_employee() {
        let (_env, _admin, employee, _contract_id, client) = setup();
        let rando = Address::generate(&_env);
        client.add_employee(&rando, &employee, &50_000_000);
    }
}