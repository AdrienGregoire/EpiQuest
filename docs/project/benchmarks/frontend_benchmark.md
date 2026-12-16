# Benchmark: Web Frontend Stack

Which web frontend technology stack should be selected for this project at the start of the project? This document compares the available options to build an interactive virtual tabletop capable of handling complex client-side state (character sheets, spellbooks, campaign management), responsive dual-view interfaces (Game Master vs. Player), and smooth 2D grid rendering.

**In short:** **React 19 with TypeScript, Vite, TanStack Query, and Tailwind CSS** is selected. Its mature ecosystem, strong static typing for complex D&D 5e SRD data structures, and declarative server-state caching provide the best foundation for a responsive, data-heavy single-page application.

## Comparative Overview

### Framework Choice: Why React 19 + TypeScript?

This project requires a highly interactive UI with nested state (stats, modifiers, inventory, conditions) and frequent state synchronization with the Rust API.

| Criterion | React 19 + TypeScript | Vue 3 + TypeScript | Angular |
| :--- | :--- | :--- | :--- |
| **Ecosystem & 2D Canvas Libraries** (Maps, grids, drag-and-drop) | **Excellent** (largest ecosystem, rich HTML5 Canvas/SVG bindings) | Good | Good |
| **Type Safety & Data Modeling** (5e SRD rules & derived stats) | **Excellent** (first-class TypeScript/TSX integration) | Good (template type-checking requires extra tooling) | **Excellent** (TypeScript by default) |
| **Server-State & Caching** (Campaigns, dice history, SRD lookups) | **Excellent** (via TanStack Query) | Good (TanStack Query / Pinia) | Average (heavier RxJS boilerplate) |
| **Build Speed & Developer Experience** | **Excellent** (instant HMR with Vite) | **Excellent** (Vite) | Average (heavier CLI/build pipeline) |
| **Verdict for the Project** | **Selected**: Best balance of flexibility, typing, and ecosystem maturity. | **Discarded**: Smaller ecosystem for complex tabletop/canvas tooling. | **Discarded**: Excessive boilerplate and steeper learning curve for rapid iteration. |

## Detailed Analysis of Technical Constraints

1. **Complex Client-Side State & Derived Data**:
   - *Character Sheets & Rules*: Displaying ability modifiers, armor class, spell slots, and action effects requires strict TypeScript interfaces matching the backend's `crates/shared` and `crates/rules` models to prevent runtime UI crashes.
2. **Asynchronous Server-State Synchronization**:
   - *TanStack Query*: Campaign lists, invitations, dice roll histories, and SRD reference lookups require caching, background refetching, and optimistic UI updates. TanStack Query eliminates manual loading/error boilerplate and keeps the UI consistent with the HTTP/JSON API.
3. **Interactive Tactical Map & Dual Views**:
   - *Game Master vs. Player*: The web client must support distinct permissions and overlays (GM-only notes/controls vs. player view) as well as future square-grid map rendering with walls, doors, and fog of war. React's component model cleanly isolates GM tools from player components.
4. **Rapid UI Iteration & Theme Support**:
   - *Tailwind CSS + Vite*: Utility-first styling makes implementing consistent light and dark themes straightforward while keeping CSS bundle sizes minimal, paired with Vite's sub-second dev server and `/api` proxy.

## Recommendation

| Role | Selected Technology | Reason |
| :--- | :--- | :--- |
| **UI Framework & Language** | **React 19 + TypeScript** | Strict type safety for RPG data structures and unmatched ecosystem for interactive web apps. |
| **Bundler & Dev Server** | **Vite** | Near-instant startup, fast HMR, and seamless local `/api` proxying to the Axum backend. |
| **Data Fetching & Routing** | **TanStack Query + React Router** | Declarative caching/invalidation for API requests and clean client-side navigation. |
| **Styling** | **Tailwind CSS** | Rapid component styling with native support for light and dark themes. |
