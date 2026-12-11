# Deployer

The factory pattern: a contract that deploys other contracts. The deployer
deploys a contract from its code hash and a salt, then initializes it with a
value, in one transaction. Only the deployer's admin can deploy.

Source: [soroban-examples/deployer](https://github.com/stellar/soroban-examples/tree/53536cf/deployer)

The example is one Cargo workspace with a member crate for each contract:

| Folder | Package | Contents |
| --- | --- | --- |
| [contract](contract/README.md) | `deployer-test-contract` | The contract that is deployed. It stores a value and returns it. |
| [deployer](deployer/README.md) | `deployer` | The factory |

## Test and build

From this folder:

```sh
make test
```

`make build` builds both contracts with `thruput build -p`. Both artifacts go
to the shared `target/thruput/`, where the deployer's guest tests load the
contract's. `make test` then runs `cargo test --workspace` and
`thruput test --workspace`.

Expected:

- Contract: `test` and `test_rv32` pass. It stores the value from
  `initialize`, and refuses a second `initialize`.
- Deployer: two native tests and two guest tests pass.
  - `test`: the Soroban test. The admin deploys the contract with the value 5,
    and the new contract returns 5. The new address is the one that the
    deployer's address, the salt, and the code hash predict.
  - `test_not_admin`: another caller gets `Error::NotAuthorized`.

## Read

1. [Deployed contract](contract/src/implementation.rs): `initialize` and
   `value`.
2. [Deployer](deployer/src/implementation.rs): `initialize` and `deploy`.
3. [Deployer's checks](deployer/tests/common/mod.rs).

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `__constructor(env, admin)` | `initialize(admin)`, and `Error::AlreadyInitialized` on a second call | Thruput has no constructor. Deploy and initialize the deployer in one transaction with `thruput deploy --init initialize`. |
| `admin.require_auth()` | `ensure(get_caller() == self.admin.get(), Error::NotAuthorized)` | The Thruput way to restrict a method to a stored admin. The admin calls `deploy` directly. |
| `deploy(wasm_hash, salt, constructor_args: Vec<Val>)` | `deploy(code_hash: ContractHash<ContractClient>, salt, value: u32)` | Thruput has no `Val`, so a factory knows the contract it deploys and calls its initializer through the typed client. thruput-examples' token factory does the same. |
| `deployer().with_address(current_contract, salt).deploy_contract(ContractExecutable::Wasm(wasm_hash), args)` | `code_hash.deploy(&DeployNonce::new(salt))`, then `deployed.client().initialize(value)` | The deploy and the initializer run in one transaction, so no one else can initialize the contract first. The address is `SHA256(deployer, nonce, code hash)`, so it does not change when the admin changes. |
| `__constructor(env, value)` in the deployed contract | `initialize(value)`, with `Error::AlreadyInitialized` | As for the deployer. |
| `upload_contract_wasm` in the test, `stellar contract upload` on a network | `setup_create_contract` in the test | On a network, a Thruput node stores code only when a transaction deploys it, so deploy the contract once before the factory deploys it by hash. Storing code without deploying it is planned. |
| The test checks `env.auths()`: the admin authorized `deploy` with its arguments | `test_not_admin` checks that another caller is refused | Thruput has no authorization tree to inspect. |
| `contractimport!` of the contract's Wasm in the test, and two standalone crates | One Cargo workspace. The deployer depends on the contract's crate | As in [cross_contract](../cross_contract/README.md). The deployer uses `ContractClient` to call `initialize`. The workspace shares one toolchain, build configuration, lockfile, and `target`. |

On a network, the new contract pays the storage deposit for the value that
`initialize` writes, so its address needs native tokens first. The tests use
`TestEnvironment::no_cost()`, which turns storage costs off. thruput-examples'
token factory shows one answer: the creator funds the predicted address before
it calls the factory.
