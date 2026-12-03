# Benchmark: Backend Language and Runtime

Which backend stack should be chosen for EpiQuest at the start of the project? This document compares three candidate stacks for managing real-time synchronization between the two views (DM / Players), the D&D 5e SRD rules engine, and 2D line-of-sight (fog of war) calculations.

**In short:** **Rust (Axum + Tokio)** is the backend stack used by this
repository. Performance, real-time communication, and access control remain
requirements to validate as those features are implemented. Rust's type system
does not replace application-level authorization or prevent every data leak.

## Comparative Overview

### Backend Choice: Why Rust?

Quick comparison justifying the stack choice for EpiQuest's immediate requirements (dual-screen sync, line-of-sight calculations, and rules engine).

| Criterion | Rust (Axum / Actix) | Node.js (TypeScript) | Go |
| :--- | :--- | :--- | :--- |
| **Raw Performance** (Grid calculations, rules engine) | **Excellent** | Average | Good |
| **Real-time Capabilities** (DM / Player synchronization) | **Excellent** (ultra-low latency) | Good (native WebSockets) | Very good |
| **Reliability & Security** | Strong type and memory safety; application authorization still required | Depends on implementation | Strong type and memory safety; application authorization still required |
| **Verdict for the Project** | **Selected**: The repository implements the backend in Rust with Axum and Tokio. | Not selected | Not selected |

## Technical Constraints

* **Responsive player view**: The player display should reflect game-master
  actions promptly. Rendering frame rate is a frontend concern.
* **2D line of sight**: The target design includes calculating visible areas on
  a grid through walls and doors.
* **Game-master data isolation**: Private notes and hidden entities must not
  be exposed to player clients; this must be enforced by server-side
  authorization and response filtering.

## Benchmark status

The figures previously listed here did not include a reproducible test
procedure or machine details, and the current repository does not contain the
line-of-sight or WebSocket benchmark implementation. They are therefore
omitted rather than presented as verified measurements. A valid comparison
should document the hardware, runtime versions, workload, repetitions, and
measurement method for every candidate.

## Recommendation

| Role | Selected Technology | Reason |
| :--- | :--- | :--- |
| **Core EpiQuest Backend** | **Rust (Axum + Tokio)** | This is the stack currently implemented in the backend repository. |
| To avoid | None established by this document | Alternative stacks have not been compared with reproducible measurements here. |