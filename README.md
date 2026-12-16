# Digiverify

<div align="center">

### **Trustless Land Registry, Multi-Signature Escrow & Judicial Governance Platform**
*End-to-end digital land title tokenization, ASBA-style bank fund blocking, real-time AI fraud & valuation scoring, biometric identity verification, and on-chain judicial oversight on Ethereum Sepolia.*

[![Blockchain](https://img.shields.io/badge/Blockchain-Ethereum_Sepolia_(11155111)-627EEA?style=for-the-badge&logo=ethereum&logoColor=white)](https://sepolia.etherscan.io/)
[![Solidity](https://img.shields.io/badge/Solidity-0.8.28-363636?style=for-the-badge&logo=solidity&logoColor=white)](https://soliditylang.org/)
[![Node.js](https://img.shields.io/badge/Backend-Node.js_/_Express_5-339933?style=for-the-badge&logo=nodedotjs&logoColor=white)](https://nodejs.org/)
[![React](https://img.shields.io/badge/Frontend-React_19_/_Vite-61DAFB?style=for-the-badge&logo=react&logoColor=black)](https://react.dev/)
[![PostgreSQL](https://img.shields.io/badge/Database-PostgreSQL-4169E1?style=for-the-badge&logo=postgresql&logoColor=white)](https://www.postgresql.org/)
[![Rust ML](https://img.shields.io/badge/ML_Inference-Rust_(digiverify--scorer)-DEA584?style=for-the-badge&logo=rust&logoColor=black)](https://www.rust-lang.org/)
[![IPFS](https://img.shields.io/badge/Storage-IPFS_/_Pinata-65C2CB?style=for-the-badge&logo=ipfs&logoColor=white)](https://ipfs.tech/)
[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg?style=for-the-badge)](LICENSE)

</div>

---

## Table of Contents

- [Overview](#overview)
- [Core Capabilities](#core-capabilities)
- [System Architecture](#system-architecture)
- [Smart Contracts (Ethereum Sepolia)](#smart-contracts-ethereum-sepolia)
- [AI & Machine Learning Risk Engine](#ai--machine-learning-risk-engine)
- [Tech Stack](#tech-stack)
- [Project Structure](#project-structure)
- [Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [1. Database Setup](#1-database-setup)
  - [2. Smart Contracts](#2-smart-contracts)
  - [3. ML Risk Scorer (Rust Inference Binary)](#3-ml-risk-scorer-rust-inference-binary)
  - [4. Backend API](#4-backend-api)
  - [5. Frontend Web App](#5-frontend-web-app)
- [API Reference Summary](#api-reference-summary)
- [Security & Governance](#security--governance)
- [License](#license)

---

## Overview

Legacy land registries are vulnerable to forged deeds, double-spending/multiple sales of the same parcel, opaque revenue approvals, and slow dispute settlement. **Digiverify** replaces fragmented paper workflows with a unified web3 + AI governance platform:

1. **Sovereign ERC-721 Land Titles**: Every approved parcel is minted as an on-chain NFT with cadastral coordinates, survey identifiers, co-ownership splits, and an SVG title certificate pinned to IPFS.
2. **Multi-Signature Escrow & ASBA Bank Holds**: Property sales require cryptographic consent from Seller, Buyer, and Land Authority alongside verified bank fund blocks before atomic title transfer.
3. **Real-Time AI Risk & Valuation Scoring**: Evaluates proposed sale prices against district benchmarks and screens transactions for AML anomalies and buyer velocity spikes.
4. **Judicial Freeze & Override Controls**: Authorized court officers can freeze disputed titles, reverse freeze orders with case citations, or execute court-ordered force transfers.
5. **Municipal Tax Vault & Succession Probate**: Tracks annual property tax assessments, issues 1-year on-chain Tax Clearance NOCs, and adjudicates legal heir succession claims.
6. **Biometric KYC & Identity Attestation**: Supports live camera liveness checks, AWS Rekognition face verification/identification, and soulbound on-chain KYC attestation.

---

## Core Capabilities

| Domain | Capabilities |
| :--- | :--- |
| **Title Registry** | Property registration, re-application after rejection, co-owner management, encumbrance flags, dynamic SVG deeds, and ERC-721 metadata endpoints. |
| **Conveyance & Escrow** | Multi-sig sale workflow (`initiated` → `buyer_signed` → `funds_blocked` → `authority_approved` → `completed`), cancellation, and automatic on-chain NFT transfer. |
| **Banking & Liens** | ASBA-style fund block requests, bank admin reference confirmation, fund release on cancellation/settlement, and on-chain lien synchronization. |
| **Court & Disputes** | Court freeze orders with case numbers and document hashes, freeze order reversals, and judicial force-transfers. |
| **Succession & Tax** | Multi-heir probate claims with basis-point share splits, revenue officer approval & execution, municipal tax assessments, and 1-year Tax Clearance NOCs. |
| **Identity & Recovery** | Wallet signature + password auth, Re-KYC requests, AWS Rekognition face verification/lookup, and multi-step lost-wallet recovery. |

---

## System Architecture

```mermaid
flowchart LR
    UI["React 19 + Vite Portal\n(Citizen & Officer Views)"] -->|REST + JWT + MetaMask| API["Node.js / Express 5 API\n(RBAC, Validation, Audit Trail)"]
    API --> PG[("PostgreSQL\nOff-chain State & Logs")]
    API --> ML["Rust ML Risk Scorer (digiverify-scorer)\n(Price Valuation + AML + Velocity)"]
    API --> IPFS["IPFS / Pinata\nDeeds, Surveys & Metadata"]
    API --> AWS["AWS Rekognition\nFace Verification & Liveness"]
    API <-->|Ethers.js v6 + Event Polling| ETH["Ethereum Sepolia\n8 Solidity Smart Contracts"]
```

---

## Smart Contracts (Ethereum Sepolia)

Compiled with **Solidity `0.8.28`** (Hardhat + OpenZeppelin `AccessControl`) and deployed on **Ethereum Sepolia (`Chain ID: 11155111`)**:

| Contract | Address | Responsibility |
| :--- | :--- | :--- |
| **`LandNFT`** | [`0xbCB28DC4eF6242572c0a65D1643595C582106249`](https://sepolia.etherscan.io/address/0xbCB28DC4eF6242572c0a65D1643595C582106249) | ERC-721 property title tokens with freeze locks and judicial force-transfer hooks. |
| **`LandRegistry`** | [`0xd6e6e94c053D204Ad535Ef8f2b01A1835696e9B1`](https://sepolia.etherscan.io/address/0xd6e6e94c053D204Ad535Ef8f2b01A1835696e9B1) | Cadastral parcel registration, authority approval, and encumbrance status. |
| **`SaleContract`** | [`0xA94321fA51b6F600Ef32Ab652965AC689D967b9B`](https://sepolia.etherscan.io/address/0xA94321fA51b6F600Ef32Ab652965AC689D967b9B) | Multi-signature sale escrow, bank fund confirmation, and atomic conveyance. |
| **`CourtOverride`** | [`0x4437904bF4cff91E91c16bB135752038d3418B8C`](https://sepolia.etherscan.io/address/0x4437904bF4cff91E91c16bB135752038d3418B8C) | Judicial freeze orders, dispute reversals, and court-ordered title transfers. |
| **`BankLienRegistry`** | [`0x6E8953f0288820bDB77CA89eaAF6c54Ff1250300`](https://sepolia.etherscan.io/address/0x6E8953f0288820bDB77CA89eaAF6c54Ff1250300) | Mortgage lien registration and ASBA liquidity verification. |
| **`InheritanceSuccession`** | [`0x712a073f1849456b13c983195a62fc79D50F52B8`](https://sepolia.etherscan.io/address/0x712a073f1849456b13c983195a62fc79D50F52B8) | Probate succession claims, heir share allocation, and title partition. |
| **`PropertyTaxVault`** | [`0x4bC7B4A62b7a97c40Bf4F028EbF043Fb0AbB7999`](https://sepolia.etherscan.io/address/0x4bC7B4A62b7a97c40Bf4F028EbF043Fb0AbB7999) | Municipal tax assessment ledger and 1-year Tax Clearance NOCs. |
| **`CitizenIdentityRegistry`** | [`0xCaa02E5ba741c314c12563dBE2eABCd2d6c5c6a3`](https://sepolia.etherscan.io/address/0xCaa02E5ba741c314c12563dBE2eABCd2d6c5c6a3) | On-chain KYC and biometric identity attestation registry. |

---

## AI & Machine Learning Risk Engine

Located in `model/`, the risk scoring pipeline trains models in Python (`scikit-learn`) and executes high-speed production inference in **Rust** (`model/rust_scorer/`, `digiverify-scorer` binary) using exported tree weights (`model/artifacts/model_export.json`), with `model/score_api.py` available as a Python CLI fallback. It combines three weighted sub-models into a `0–100` composite score:

- **Price Valuation Model (30%)**: Random Forest regressor predicting fair market price using district, BHK/parcel type, square footage, and a calibrated bulk-land discount curve for large acreage.
- **AML Anomaly Detector (35%)**: Isolation Forest screening transaction value, 90-day wallet velocity, average transfer size, wallet age, and counterparty count.
- **Buyer Velocity & Income Check (35%)**: Evaluates affordability ratio and short-window transaction bursts to flag potential shell or wash activity.

---

## Tech Stack

| Layer | Technologies |
| :--- | :--- |
| **Smart Contracts** | Solidity `0.8.28`, Hardhat, OpenZeppelin Contracts, Ethers.js `v6` |
| **Backend** | Node.js, Express `v5`, PostgreSQL (`pg`), Zod, Helmet, Multer, JWT, bcrypt |
| **Frontend** | React `19`, Vite, Tailwind CSS `v4`, React Router `v7`, Lucide React |
| **Machine Learning** | Rust (`digiverify-scorer` inference binary), Python 3, Scikit-Learn (training & export), Pandas, NumPy, Joblib |
| **Storage & Biometrics** | IPFS (Pinata), AWS Rekognition |

---

## Project Structure

```text
Digiverify/
├── backend/                 # Express 5 REST API & blockchain orchestrator
│   ├── blockchain/          # Contract ABIs, providers, and transaction helpers
│   ├── config/              # Env config, PostgreSQL pool, constants, schema.sql
│   ├── controllers/         # Request handlers (auth, properties, sales, tax, succession, biometric, court)
│   ├── events/              # Sepolia event polling listener syncing transfers to PostgreSQL
│   ├── middlewares/         # JWT auth, RBAC, Zod validation, rate limiting, timeouts, error handler
│   ├── models/              # PostgreSQL data access layer
│   ├── routes/              # Modular Express route definitions
│   ├── services/            # Domain logic, ML integration, Pinata metadata, AWS Rekognition
│   └── utils/               # Crypto helpers, temp IPFS cache, Zod schemas
├── contracts/               # Hardhat Solidity workspace & Sepolia deployment artifacts
├── frontend/                # React 19 + Vite Citizen & Officer Portal
└── model/                   # ML risk scoring, training, and Rust inference engine
    ├── artifacts/           # Trained joblib weights & exported model_export.json
    ├── rust_scorer/         # Rust inference binary (digiverify-scorer)
    ├── export_to_json.py    # Exports scikit-learn trees/scalers to JSON for Rust
    ├── train_models.py      # Model training script
    └── score_api.py         # Python CLI fallback scorer
```

---

## Getting Started

### Prerequisites

- **Node.js** `>= 18.x` and **npm** `>= 9.x`
- **PostgreSQL** `>= 14.x`
- **Rust** (`cargo`) for building the `digiverify-scorer` ML inference binary
- **Python** `>= 3.10` (for model training / JSON export or Python fallback)
- **MetaMask** configured for **Ethereum Sepolia Testnet**

### 1. Database Setup

```bash
createdb digiverify
psql -d digiverify -f backend/config/schema.sql
```

### 2. Smart Contracts

The contracts are already deployed on Sepolia (`contracts/deployments.json`). To compile or redeploy:

```bash
cd contracts
npm install
npx hardhat compile
npx hardhat run scripts/deploy.js --network sepolia
```

### 3. ML Risk Scorer (Rust Inference Binary)

Build the `digiverify-scorer` inference binary used by `backend/services/mlRiskService.js`:

```bash
cd model/rust_scorer
cargo build --release
```

*(Optional)* To retrain or re-export weights to `model/artifacts/model_export.json`:

```bash
cd model
python3 export_to_json.py
```

### 4. Backend API

```bash
cd backend
npm install
cp .env.example .env
```

Update `backend/.env` with your PostgreSQL credentials, `JWT_SECRET` / `JWT_REFRESH_SECRET`, `SEPOLIA_RPC_URL`, `SIGNER_PRIVATE_KEY`, and optional `PINATA_API_KEY` / `PINATA_SECRET_API_KEY` and AWS Rekognition keys, then start the server:

```bash
npm run dev
```

The API listens on `http://localhost:5000` (health check at `/` and endpoint index at `/api/docs`).

### 5. Frontend Web App

```bash
cd frontend
npm install
npm run dev -- --host
```

The portal opens at `http://localhost:5173`.

---

## API Reference Summary

| Prefix | Purpose |
| :--- | :--- |
| `/api/auth` | Wallet nonce challenge, EIP-191 signature login, password login, JWT refresh, `/me`. |
| `/api/onboarding` | Registration nonce verification and citizen onboarding. |
| `/api/users` | Citizen profile, KYC / Re-KYC submission, Face ID binding, notifications, wallet recovery. |
| `/api/properties` | Parcel registration, reapplication, search, documents, freeze orders, ERC-721 metadata & SVG deed. |
| `/api/sales` | Sale initiation, buyer/seller multi-sig signing, cancellation, and atomic completion. |
| `/api/bank` | ASBA fund block requests, bank confirmation, fund release, and transaction block lookup. |
| `/api/biometric` | Liveness checks, 1:1 face verification, and officer citizen face identification. |
| `/api/succession` | Legal heir probate claim filing, revenue approval, rejection, and title execution. |
| `/api/tax` | Property tax summaries, assessment recording, tax settlement, and Tax Clearance NOCs. |
| `/api/risk` | Sale risk scoring, cached/live property valuations, and custom risk evaluation. |
| `/api/admin` | Officer portal APIs: KYC/property/sale approvals, encumbrances, court freezes, wallet explorer, audit logs, and Sepolia health telemetry. |
| `/api/ipfs` | Temporary document upload endpoint before Pinata pinning. |

---

## Security & Governance

- **Cryptographic Role Separation**: Smart contracts enforce `DEFAULT_ADMIN_ROLE`, `AUTHORITY_ROLE`, `BANK_ROLE`, and `COURT_ROLE` via OpenZeppelin `AccessControl`.
- **Append-Only Audit Trail**: All critical citizen, officer, bank, and court actions are logged to `audit_logs` alongside transaction hashes and metadata.
- **On-Chain / Off-Chain Reconciliation**: Automatic event polling and fallback NFT transfers keep PostgreSQL ownership state synchronized with `LandNFT`.
- **Sensitive Data Protection**: Government IDs are encrypted at rest (`AES-256-CBC`) and passwords hashed with `bcrypt`.

---

## License

Licensed under the **Apache License, Version 2.0**. See [LICENSE](LICENSE) for details.

---

<div align="center">
  <sub>Built by <b>Team Desapphire</b></sub>
</div>
