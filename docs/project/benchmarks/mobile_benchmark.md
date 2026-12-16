# Benchmark: Mobile Stack Selection

Which mobile framework should be selected for this project to deliver companion applications on both Android and iOS? This document compares cross-platform and native options for giving players and game masters mobile access to campaigns, authentication, character sheets, and dice rolling.

**In short:** **Kotlin Multiplatform (KMP) with Compose Multiplatform and Ktor** is selected. It allows sharing business logic, networking, and declarative UI across Android and iOS in a single statically typed language while preserving native performance and compilation.

## Comparative Overview

### Mobile Choice: Why Kotlin Multiplatform + Compose Multiplatform?

The project needs to support both Android and iOS without maintaining two completely separate codebases, while keeping strong type safety and native-level performance.

| Criterion | Kotlin Multiplatform (Compose + Ktor) | Flutter (Dart) | React Native (TypeScript) | Native (Swift + Kotlin) |
| :--- | :--- | :--- | :--- | :--- |
| **Code Sharing (Android & iOS)** | **Excellent** (shared UI via Compose + shared domain/networking) | **Excellent** (shared UI and logic) | **Excellent** (shared UI and logic) | Poor (100% duplicated codebases) |
| **Performance & Compilation** | **Excellent** (compiles to JVM bytecode on Android & native binary on iOS, no JS bridge) | **Excellent** (AOT compiled) | Good (JS runtime overhead) | **Excellent** (100% native) |
| **Type Safety & Domain Modeling** (SRD stats, dice expressions) | **Excellent** (null-safe Kotlin with sealed classes & `kotlinx.serialization`) | Good (sound null safety in Dart) | Good (TypeScript) | **Excellent** |
| **Native Interoperability** | **Excellent** (direct access to Android SDK and iOS frameworks without wrappers) | Average (requires MethodChannels) | Average (requires native modules) | **Excellent** |
| **Verdict for the Project** | **Selected**: Native performance, shared UI/logic, and best-in-class type safety. | **Discarded**: Introduces a separate Dart ecosystem and platform channel friction. | **Discarded**: Runtime bridge overhead and heavier native dependency management. | **Discarded**: Too costly to develop and maintain two separate apps within project scope. |

## Detailed Analysis of Technical Constraints

1. **Shared Networking & Session Management**:
   - *Ktor Client + `kotlinx.serialization`*: Authentication, session cookie handling, and JSON serialization with the Axum backend can be written once in `commonMain` and reused identically across Android and iOS.
2. **Unified Declarative UI**:
   - *Compose Multiplatform*: Building screens (authentication, campaign overview, mobile dice roller, and quick character lookup) with a single declarative UI toolkit avoids duplicating layouts while remaining responsive on mobile screen sizes.
3. **Strong Domain Modeling for RPG Mechanics**:
   - *Kotlin Type System*: Representing dice rolls, character attributes, and campaign roles with Kotlin's sealed hierarchies and data classes mirrors the strict modeling philosophy of the Rust backend (`crates/shared`).
4. **Incremental Native Flexibility**:
   - Unlike fully sandboxed cross-platform frameworks, KMP allows dropping down to platform-specific Android or iOS APIs (such as biometric auth, haptic feedback for dice rolls, or secure token storage) whenever needed.

## Recommendation

| Role | Selected Technology | Reason |
| :--- | :--- | :--- |
| **Cross-Platform Framework** | **Kotlin Multiplatform (KMP)** | Shares networking, state, and business logic across Android and iOS with native compilation. |
| **UI Toolkit** | **Compose Multiplatform** | Modern, declarative UI shared across both mobile platforms without maintaining dual view layers. |
| **HTTP & Serialization** | **Ktor Client** | Multiplatform asynchronous HTTP client suited for cookie-based sessions and JSON APIs. |
