# Soroban Todo List DApp
Soroban Todo List DApp - Blockchain-Based Decentralized Task Management System

## Project Description
Soroban Todo List DApp is a decentralized smart contract solution built on the Stellar blockchain using the Soroban SDK. It provides a secure, immutable platform for managing personal tasks and to-do items directly on the blockchain ledger. The contract ensures that your data is stored transparently and is only manageable through predefined smart contract functions, eliminating reliance on centralized database providers or cloud trackers.

The system allows users to add tasks, track total task counts, and retrieve specific items using a robust composite storage design, leveraging the high efficiency and speed of the Stellar network.

## Project Vision
Our vision is to introduce sovereign task tracking to the digital workspace by:

- **Decentralizing Productivity Data**: Moving daily planning and task logs from centralized servers to a global, distributed blockchain.
- **Ensuring Complete Data Control**: Empowering users to have absolute ownership and privacy over their personal schedule records.
- **Guaranteeing Ledger Immutability**: Providing a permanent, tamper-proof audit trail of completed items that cannot be altered or wiped out by server failures.

## Key Features

### 1. **On-Chain Task Creation**
- Append new tasks to your personal to-do list with a single function call.
- Automated sequential ID generation for unique task tracking.
- Implements stateful persistence on Stellar's instance storage layer.

### 2. **Global Tracking State**
- Keeps a live, real-time counter of total created tasks on-chain.
- Easily fetch aggregate metrics to sync seamlessly with frontend progress bars.

### 3. **Defensive Data Retrieval**
- Quickly look up individual tasks by their unique ID string.
- Includes default fallback handling that gracefully returns errors or placeholders if an item doesn't exist.

## Smart Contract Architecture
The decentralized backend exposes three core developer functions to manage the task ledger:

### Exported Functions
- add_todo — Appends a new task item to storage and increments the global tracking index. Returns the generated Task ID.
- get_count — Reads and returns the total number of tasks logged in the contract instance.
- get_todo — Looks up a task by its ID. Returns the text if found, or "Not Found" if the ID doesn't exist.

### Network Deployment Details

- **Network**: Stellar Testnet
- **Target Architecture**: wasm32v1-none
- **Contract Address**: CBR25RGBQTMG4ZYSGWOPGVBC5XYU6ZQFNUQGAAJKY3BA37N2XEV2STCU

## Technical Setup & Requirements

- **Language**: Rust (Stable toolchain)
- **Framework**: Soroban SDK
- **Compiler Target**: wasm32v1-none

### Interacting via Stellar CLI
- To build the contract locally from your workspace root:
stellar contract build

- To append a new task item directly to the blockchain ledger:
stellar contract invoke \
  --id CBR25RGBQTMG4ZYSGWOPGVBC5XYU6ZQFNUQGAAJKY3BA37N2XEV2STCU \
  --source-account developer \
  --network testnet \
  -- \
  add_todo \
  --text "Verify my Soroban smart contract works"

  - To fetch that task back from the ledger:
  stellar contract invoke \
  --id CBR25RGBQTMG4ZYSGWOPGVBC5XYU6ZQFNUQGAAJKY3BA37N2XEV2STCU \
  --source-account developer \
  --network testnet \
  -- \
  get_todo \
  --id 1