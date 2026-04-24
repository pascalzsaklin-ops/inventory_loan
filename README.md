# Project Title

Inventory Loan – Store Inventory Financing Smart Contract on Stellar

## Project Vision

This project provides a Soroban smart contract that enables **store inventory financing** on the Stellar blockchain. Store owners can request loans backed by their inventory value, and lenders can approve and fund those loans directly on-chain.

---

## Description

A Soroban smart contract dApp that facilitates **inventory-backed loans** on Stellar Testnet. Store owners pledge inventory value as collateral to secure financing, while lenders can approve loans and track repayment status on-chain.

---

## Features

### 1. Loan Request
- Store owners can request loans using their inventory as backing
- Each loan stores the store address, inventory value, and requested loan amount
- Loans are assigned a unique ID for tracking

### 2. Loan Approval
- Lenders can approve pending loans by providing their address
- Approved loans store the lender information and finalize loan terms on-chain

### 3. Loan Repayment
- Store owners can mark their loans as repaid
- On-chain tracking of repayment status ensures transparency

### 4. Loan Lookup
- Anyone can query loan details by loan ID
- Returns full loan state: store, lender, inventory value, loan amount, repaid status

### 5. On-chain Transparency
- All loan states are stored permanently on the blockchain
- Full loan history is verifiable by any party

---

## Contract

- **Network**: Stellar Testnet
- **Contract ID**: [CBGH6P2FZGAA7NVUL35EU5SA4Q4DHDF6ZIY6I3XBRDIY4HZJJD5QV2HR](https://stellar.expert/explorer/testnet/tx/12729a1bfa00fd834fd7cbd0b891def025e34f2815ad289dc70d1131ad326bf5)

![screenshot](https://i.ibb.co/gbMRSwRK/image.png)

---

## Future Scopes

### 1. Interest Rates
- Add configurable interest rates set by lenders during approval

### 2. Collateral Liquidation
- Allow lenders to liquidate inventory collateral if a loan defaults

### 3. Multi-lender Loans
- Enable multiple lenders to fund a single loan (pooled lending)

### 4. Loan Expiration
- Add time-based loan expiration for unapproved loan requests

### 5. Frontend dApp
- Build a React or plain HTML/JS web interface for easier interaction

### 6. Tokenized Loan Shares
- Represent loans as tokens that lenders can trade or fractionalize

---

## Profile

- **Name:** pascalzsaklin
