# Asset Management Protocol - Architecture Diagram

## System Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     STELLAR BLOCKCHAIN                          │
│                                                                 │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              Asset Management Protocol                    │  │
│  │                                                           │  │
│  │  ┌─────────────────┐      ┌────────────────────┐        │  │
│  │  │  Portfolio      │◄────►│  Access Control    │        │  │
│  │  │  Manager        │      │                    │        │  │
│  │  │                 │      │  - Roles           │        │  │
│  │  │  - Deposits     │      │  - Managers        │        │  │
│  │  │  - Withdrawals  │      │  - Clients         │        │  │
│  │  │  - Rebalance    │      │  - Authorization   │        │  │
│  │  │  - Transfers    │      └────────────────────┘        │  │
│  │  └────────┬────────┘                                     │  │
│  │           │                                               │  │
│  │           │         ┌────────────────────┐              │  │
│  │           └────────►│  Fee Manager       │              │  │
│  │                     │                    │              │  │
│  │                     │  - Management Fees │              │  │
│  │                     │  - Performance Fees│              │  │
│  │                     │  - Fee Accrual     │              │  │
│  │                     │  - Collection      │              │  │
│  │                     └────────────────────┘              │  │
│  │                                                           │  │
│  │           ┌────────────────────┐                         │  │
│  │           │  Compliance        │                         │  │
│  │           │                    │                         │  │
│  │           │  - Token Whitelist │                         │  │
│  │           │  - Address Blocking│                         │  │
│  │           │  - Transaction     │                         │  │
│  │           │    Limits          │                         │  │
│  │           │  - Audit Trail     │                         │  │
│  │           └────────────────────┘                         │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

## Component Interactions

```
┌──────────┐         ┌──────────────┐         ┌─────────────┐
│  Admin   │────────►│ Initialize   │────────►│ Configure   │
└──────────┘         │ Contracts    │         │ Rules       │
                     └──────────────┘         └─────────────┘
                            │
                            ▼
┌──────────┐         ┌──────────────┐         ┌─────────────┐
│ Manager  │────────►│ Register     │────────►│ Set Fee     │
└──────────┘         │ Manager      │         │ Structure   │
                     └──────────────┘         └─────────────┘
                            │
                            ▼
┌──────────┐         ┌──────────────┐         ┌─────────────┐
│  Client  │────────►│ Onboard      │────────►│ Create      │
└──────────┘         │ Client       │         │ Portfolio   │
                     └──────────────┘         └─────────────┘
                            │
                            ▼
                     ┌──────────────┐
                     │ Fund         │
                     │ Portfolio    │
                     └──────┬───────┘
                            │
                ┌───────────┴──────────┐
                │                      │
                ▼                      ▼
         ┌─────────────┐      ┌──────────────┐
         │ Manage &    │      │ Calculate &  │
         │ Rebalance   │      │ Collect Fees │
         └─────────────┘      └──────────────┘
```

## Data Flow: Deposit Operation

```
1. Client initiates deposit
         │
         ▼
2. Access Control: Verify client relationship
         │
         ├─► Authorized? ──NO──► Reject
         │
         YES
         │
         ▼
3. Compliance: Check transaction
         │
         ├─► Token allowed?
         ├─► Amount within limits?
         ├─► Address not blocked?
         │
         ├─► FAIL ──► Reject & Record
         │
         PASS
         │
         ▼
4. Portfolio Manager: Execute deposit
         │
         ├─► Transfer tokens
         ├─► Update portfolio
         ├─► Emit event
         │
         ▼
5. Compliance: Record transaction
         │
         ▼
6. Success! Portfolio updated
```

## Data Flow: Fee Collection

```
1. Time passes, portfolio grows
         │
         ▼
2. Fee Manager: Calculate fees
         │
         ├─► Management Fee (time-based)
         ├─► Performance Fee (profit-based)
         ├─► Compare to High Water Mark
         │
         ▼
3. Fee Manager: Accrue fees
         │
         ▼
4. Manager requests collection
         │
         ▼
5. Access Control: Verify manager
         │
         ├─► Has Manager role? ──NO──► Reject
         │
         YES
         │
         ▼
6. Fee Manager: Transfer fees
         │
         ├─► Deduct from accrued
         ├─► Update HWM if needed
         ├─► Emit event
         │
         ▼
7. Success! Fees collected
```

## Role-Based Access Matrix

```
┌──────────────┬────────┬─────────┬──────────┬────────┐
│ Operation    │ Admin  │ Manager │ Auditor  │ Client │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Grant Role   │   ✓    │    ✗    │    ✗     │   ✗    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Assign Mgr   │   ✓    │    ✗    │    ✗     │   ✗    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Set Fees     │   ✓    │    ✗    │    ✗     │   ✗    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Add Token    │   ✓    │    ✗    │    ✗     │   ✗    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Create Port  │   ✗    │    ✓    │    ✗     │   ✗    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Rebalance    │   ✗    │    ✓    │    ✗     │   ✗    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Collect Fees │   ✗    │    ✓    │    ✗     │   ✗    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Deposit      │   ✗    │    ✗    │    ✗     │   ✓    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ Withdraw     │   ✗    │    ✗    │    ✗     │   ✓    │
├──────────────┼────────┼─────────┼──────────┼────────┤
│ View History │   ✓    │    ✓    │    ✓     │   ✓    │
└──────────────┴────────┴─────────┴──────────┴────────┘
```

## State Transitions: Portfolio Lifecycle

```
   ┌────────────┐
   │  CREATED   │ ◄── create_portfolio()
   └─────┬──────┘
         │
         │ deposit()
         ▼
   ┌────────────┐
   │   FUNDED   │
   └─────┬──────┘
         │
         │ rebalance()
         ▼
   ┌────────────┐
   │  MANAGED   │ ◄──┐
   └─────┬──────┘    │
         │           │
         │ fees      │ rebalance()
         ▼           │
   ┌────────────┐    │
   │ACCRUING    │────┘
   │FEES        │
   └─────┬──────┘
         │
         │ withdraw() (partial)
         ├────────────────────┐
         │                    │
         ▼                    ▼
   ┌────────────┐      ┌────────────┐
   │ PARTIAL    │      │   CLOSED   │
   │ WITHDRAWN  │      │            │
   └────────────┘      └────────────┘
         │
         │ rebalance()
         │
         └─────► Back to MANAGED
```

## Fee Calculation Flow

```
Portfolio Value Timeline:

Time:    T0          T1          T2          T3
        ┌───────────┬───────────┬───────────┐
Value:  │ $1M       │ $1.2M     │ $1.1M     │ $1.3M
        │           │           │           │
HWM:    │ $1M       │ $1.2M     │ $1.2M     │ $1.3M
        └───────────┴───────────┴───────────┘
                │           │           │
                ▼           ▼           ▼
Mgmt Fee:    $0 (init)   $X         $Y         $Z
Perf Fee:    $0 (init)   $40K       $0         $20K
                         (on $200K) (none)    (on $100K)

HWM updated only when new peak reached
Performance fee only on new profits
```

## Compliance Validation Pipeline

```
Transaction Request
        │
        ▼
┌───────────────────┐
│ Pre-Validation    │
└────────┬──────────┘
         │
    ┌────┴────┐
    │ Token   │ ──► Allowed?
    │ Check   │
    └────┬────┘
         │
    ┌────▼────┐
    │ Address │ ──► Not Blocked?
    │ Check   │
    └────┬────┘
         │
    ┌────▼────┐
    │ Amount  │ ──► Within Limits?
    │ Check   │
    └────┬────┘
         │
    ┌────▼────────┐
    │ Daily Limit │ ──► Not Exceeded?
    │ Check       │
    └────┬────────┘
         │
    ┌────▼────────────┐
    │ Concentration   │ ──► Within Target?
    │ Check           │
    └────┬────────────┘
         │
         ▼
    ┌─────────┐
    │ Execute │
    └────┬────┘
         │
         ▼
    ┌─────────┐
    │ Record  │
    └─────────┘
```

## Storage Architecture

```
┌─────────────────────────────────────────────┐
│         CONTRACT STORAGE LAYOUT             │
├─────────────────────────────────────────────┤
│                                             │
│  INSTANCE STORAGE (Immutable Config)        │
│  ├─ Admin Address                           │
│  ├─ Contract References                     │
│  └─ Initialized Flag                        │
│                                             │
│  PERSISTENT STORAGE (Long-term Data)        │
│  ├─ User Roles                              │
│  ├─ Manager-Client Relationships            │
│  ├─ Portfolio Data                          │
│  ├─ Fee Configurations                      │
│  ├─ Transaction History                     │
│  └─ High Water Marks                        │
│                                             │
│  TEMPORARY STORAGE (Short-term)             │
│  ├─ Daily Transaction Counts                │
│  └─ Temporary Compliance Flags              │
│                                             │
└─────────────────────────────────────────────┘
```

## Integration Points

```
External Systems                Protocol Contracts
┌──────────────┐              ┌──────────────────┐
│   DEX/AMM    │◄────────────►│ Portfolio Mgr    │
│  (Swaps)     │              │  (Rebalancing)   │
└──────────────┘              └──────────────────┘

┌──────────────┐              ┌──────────────────┐
│  Token       │◄────────────►│ Compliance       │
│  Contracts   │              │  (Whitelist)     │
└──────────────┘              └──────────────────┘

┌──────────────┐              ┌──────────────────┐
│  Price       │◄────────────►│ Fee Manager      │
│  Oracles     │              │  (Valuation)     │
└──────────────┘              └──────────────────┘

┌──────────────┐              ┌──────────────────┐
│  Frontend    │◄────────────►│ All Contracts    │
│  Dashboard   │              │  (Queries)       │
└──────────────┘              └──────────────────┘
```

## Deployment Sequence

```
1. Deploy Access Control
         │
         ▼
2. Deploy Fee Manager
         │
         ▼
3. Deploy Compliance
         │
         ▼
4. Deploy Portfolio Manager
         │
         ▼
5. Initialize Access Control
         │
         ▼
6. Initialize Fee Manager
         │
         ▼
7. Initialize Compliance
         │
         ▼
8. Initialize Portfolio Manager
   (with contract references)
         │
         ▼
9. Configure System
   (tokens, fees, limits)
         │
         ▼
10. Ready for Operation!
```

## Event Emission Flow

```
Contract Operation
        │
        ▼
   Execute Logic
        │
        ▼
   Emit Event ──────► Blockchain Event Log
        │
        │              │
        ▼              ▼
   Continue      ┌──────────────┐
   Execution     │  Off-chain   │
                 │  Listeners   │
                 └──────┬───────┘
                        │
                        ▼
                 ┌──────────────┐
                 │  Analytics   │
                 │  Dashboard   │
                 │  Alerts      │
                 └──────────────┘
```

---

## Legend

- `►` : Data flow direction
- `◄►` : Bidirectional communication
- `✓` : Allowed operation
- `✗` : Denied operation
- `│` : Sequential flow
- `├─►` : Conditional branch

This architecture provides a complete, modular, and scalable solution for professional asset management on Stellar blockchain.
