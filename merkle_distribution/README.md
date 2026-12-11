# Merkle distribution

Distributes tokens to receivers that are fixed in advance, such as an
airdrop, rewards, or vesting. The contract stores only the root of a Merkle
tree of the receivers and their amounts. A claim gives a receiver, an amount,
and a proof that they are a leaf of the tree. Proofs are made off chain.

The tests use the [token port](../token/README.md) as the token.
thruput-examples' [airdrop](https://github.com/thruputchain/thruput-examples/tree/main/contracts/airdrop)
shows the same goal with an allowlist instead of Merkle proofs.

Source: [soroban-examples/merkle_distribution](https://github.com/stellar/soroban-examples/tree/53536cf/merkle_distribution)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: five native tests and five RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test_valid_claim` | The Soroban test: a relayer submits a valid claim, and the receiver gets the amount. |
| `test_double_claim` | The Soroban test: a second claim of an index throws `Error::AlreadyClaimed`. |
| `test_bad_claim` | The Soroban test: a claim with another amount throws `Error::InvalidProof`. |
| `test_funding_needs_allowance` | `initialize` pulls the funding through the funder's allowance. Without one, the token refuses it. |
| `test_same_block_claims` | Two claims of one index in one block: only one lands, though the contract holds enough tokens for both. Claims of different indexes in one block both land. |

## Read

1. [Contract](src/implementation.rs): the `Receiver` leaf, the proof check,
   then `initialize` and `claim`.
2. [Checks](tests/common/mod.rs): `tree()` builds the tree off chain, then the
   shared tests. [test.rs](tests/test.rs) runs them natively and
   [test_rv32.rs](tests/test_rv32.rs) runs them in the guest.

## How a tree is built

Each leaf is a `Receiver { index, address, amount }`. Its hash is the SHA-256
of its canonical encoding, `encode_xdr(&receiver)`. A node's hash is the
SHA-256 of its two children's hashes, smaller first, so a proof needs no left
or right flags. `#[contract_type(export)]` puts `Receiver` in the contract
spec, so a tool in any language can encode leaves with the spec. The tests'
`tree()` builds the tree with the `sha2` crate, as such a tool would.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `__constructor(root_hash, token, funding_amount, funding_source)`, which moves the funding with `token.transfer(funding_source, contract, amount)` | `initialize(root_hash, token, funding_amount)`, which pulls the funding from the caller with `transfer_from` | The contract is the token's caller, so it needs an allowance. The funder deploys the contract, gives it an allowance, and initializes it, in one transaction. A second call throws the new `Error::AlreadyInitialized`. |
| `token: Address` | `token: Address<ERC20Client>` | A typed address names the client that calls it, as in airdrop. |
| `root_hash: BytesN<32>` and `proof: Vec<BytesN<32>>` | `root_hash: SHA256Hash` and `proof: VecM<SHA256Hash, 32>` | The SDK's hash type. The proof is bounded: 32 levels allow 2^32 leaves. |
| A leaf's hash is the SHA-256 of `Receiver.to_xdr()` | The SHA-256 of `encode_xdr(&receiver)` | Thruput's canonical encoding. The Soroban test's fixed root and proof come from Soroban's encoding, so the tests build their own tree. |
| `claim` returns `Result<(), Error>` | `claim` throws `Error::AlreadyClaimed` or `Error::InvalidProof` | Thruput methods throw errors. |
| A claimed flag for each index in instance storage | `Map<u32, Value<bool>>`, written with `set_exclusive` | Claims in one block read the same snapshot, so two claims of one index both see it unclaimed. The exclusive write lets only one land. With a plain `set`, both land and the receiver is paid twice. One entry for each index, not a bitmap, keeps claims of different indexes from conflicting. `test_same_block_claims` shows both. |
| The test checks that `env.auths()` is empty: a claim needs no authorization | A relayer, not the receiver, submits each claim | Anyone can submit a claim. The tokens go to the receiver in the leaf. |
| The receiver is a fixed `C...` address | `ContractAddress::named("receiver3")` | The tests build their own tree, so they can use any address. |

On a network, the contract pays the storage deposit for each claimed flag, so
deploy it with `thruput deploy --fund`. The tests use
`TestEnvironment::no_cost()`, which turns storage costs off.
