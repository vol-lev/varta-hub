# 🛡️ Varta-Hub Domain Specification

## 1. Ubiquitous Language

### **Core Entities**
* **Device**: A physical hardware unit (e.g., SLZB-06, ESP32). A container for one or more Sensors and Indicators. And it's logical entity representing a complex device (e.g., Robot Vacuum). It acts as a container for multiple **Sensors** and **Indicators**.
  **Device Type** a description of the device capabilities that can be added in runtime to define device sensors, indicators (and commands in future versions). 
* **Sensor** (also known as **channel**): A single, typed data stream within a Sensor. Every channel has a unique name and specific Value Type (e.g., `robovac_01.battery` or `robovac_01.status`).
* **Measurement**: A single, normalized data point produced for a specific **Channel**, containing a value and a `TickID`.

### **Value Types**
The normalization engine converts raw MQTT data into one of the following internal types:
* **Metric**: A 1-dimensional numerical value (e.g., Temperature, Voltage).
* **Indicator**: A named binary state (**true** | **false**). Represents high-level conditions (e.g., `IsAway`, `SecurityArmed`).
* **Status**: A categorical label/enum (e.g., "Cleaning", "Docked", "Stuck"). Used for analysis of duration-in-status and transitions.
* **Vector**: A composite numerical measurement (e.g., `[x, y]` coordinates, `[x, y, z]` accelerometer data).
* **Identity (Phase 2)**: A unique token or identifier (e.g., RFID UID, Bluetooth MAC address).
* **DateTime (Phase 2)**: Specific timestamps for scheduled events (e.g., "Next Filter Service", "Warranty Expiry").

### **The Pulse & Snapshot**
* **Tick**: The fundamental unit of time defined by a configurable frequency, default is **10Hz**.
* **TickTS**: The absolute time offset from the unix epoch. 
* **System Instant**: The complete snapshot of all Sensor and Indicator values at a specific `TickID`.
* **Snapshot Store**: The in-memory "Hot" version of the current System Instant.

### **Context & Reactions**
* **Metadata** (type) and **MetadataValue** (instance): A key-value pair providing context (e.g., `room:kitchen`). Metadata define the **Identity** of a sensor.
* **MetadataValue ID**: A unique integer identifier for a specific combination of tags, used to optimize historical storage.
* **POI (Point of Interest)**: A dynamic query of sensors based on Metadata.
* **Reaction**: An asynchronous flow or sequence triggered by state changes (e.g., `DepartureSequence`).

## 2. System Clock & The Pulse
To ensure deterministic behavior and immunity to system lag, Varta-Hub utilizes a **Time-Anchored State Machine**.

### [Phase 2] **The Pulse Thread**
A dedicated synchronous thread calculates the `TickIS` based on the real-world wall clock. 
* **Synchronization**: If the system reboots or slows down, the Pulse Thread calculates the *actual* current `TickTS` from the Unix Epoch, preventing logic "drift."
* **Communication**: Uses `tokio::sync::broadcast`. This "Megaphone" model ensures that all subsystems (Ingestion, Logic, Vault) receive the same `TickTS` pulse simultaneously.


## 3. Data Strategy: Events & Snapshots
Varta-Hub implements a dual-path storage strategy to balance high-fidelity debugging with long-term analytics.

### **Historical data for analysis: The telemetry (event) store**
* **Action**: Every normalized **Measurement** (per Sensor) is written to a telemetry measurements.
* **Purpose**: Provides visibility into every single "burst" or spike from a single source. Every row is correlated via `TickTS`.

### **Current state persistence: The snapshot store**
* **Action**: Every $N$ seconds (e.g., 15s), the engine persists the entire **System Instant**.
* **Multi-sensor Storage**: Uses **JSON** payloads. All current channel values for a Sensor are bundled into a single JSON object to handle varying structures without schema changes.
* **Optimization**: Uses **Tag-Set IDs**. Instead of duplicating strings, each row references a pre-computed ID representing a specific set of tags.
* **Analysis**: Optimized for **Grafana** via `json_extract()` and SQL joins.

## 4. [Phase2] The Rules Engine (Logic Phase)
The Rules Engine evaluates the current **System Instant** on every tick using **Rhai** scripts. It is the pure-logic core that produces derived knowledge before any actions are taken.

### **Capabilities**
* **Virtual Metrics**: Calculate new values derived from multiple sensors (e.g., Heat Index from Temperature + Humidity, Power from Voltage × Current).
* **Indicator Evaluation**: Evaluate and update binary flags based on channel values or cross-channel conditions (e.g., `IsOverheating = True` when temp > threshold).
* **Transition Detection**: Flag status changes that the Reaction Engine should inspect (e.g., setting `PotentialExit = True` when `FlatDoor` flips to Closed).

### **Design**
* **Hot-Reloadable**: Rhai scripts can be updated without restarting the engine.
* **Pure & Side-Effect-Free**: Rules read from the System Instant and write back derived Measurements/Indicators — they never perform I/O or trigger actions directly.
* **Runs before Reactions**: The Rules Engine always completes before the Reaction Engine inspects the updated System Instant.

## 5. [Phase2] The Reaction Engine (Action Phase)
Reactions are stateful, asynchronous flows. They solve complex "Physical World" problems by tracking the order of events across multiple ticks. The Reaction Engine consumes the enriched System Instant **after** the Rules Engine has finished.

### **Example: The "Outside Closure" Sequence**
To detect a user leaving through a two-door system (Flat ➔ Tambour):

1.  **Stage 1**: `FlatDoor` Indicator flips to **Closed**. The Rules Engine sets a transient indicator `PotentialExit = True`.
2.  **Stage 2**: `TambourDoor` Indicator flips to **Closed**.
3.  **Validation**: The Reaction Engine verifies that the `Tambour_TickID` is greater than the `Flat_TickID` and within the allowed 60s window.
4.  **Execution**: If valid, the engine triggers or resumes the **Reaction** (e.g., `CheckWindowsAndNotify`).

## 6. Technical Stack

| Component | Technology | Role |
| :--- | :--- | :--- |
| **Core Engine** | **Rust** (Tokio) | Logic & Thread Management |
| **Messaging** | `tokio::sync::broadcast` | Distributing the Tick Pulse |
| **Rules Engine** | **Rhai** | Hot-reloadable scriptable rules |
| **Database** | **SQLite** | Local-first persistent storage |
| **Networking** | **WireGuard** | Secure, "Dark Infrastructure" Mesh |

## 7. Implementation Principles
* **Deterministic Logic**: All state changes must be tied to a `TickID`.
* **Multi-Channel Fan-Out**: Normalization must decompose a single MQTT payload into multiple independent Channel updates.
* **Permissive Ingestion**: The vault accepts "Unknown" values for Status channels to preserve history; "Possible Values" metadata is reserved for strict validation within the Rules Engine.
* **Isolation**: The Ingestion layer (MQTT) must be decoupled from the Logic layer via async channels.
* **Silent Operation**: Software must be optimized for low-power ARM/x86 fanless hardware; avoid high-disk-I/O "churn" to protect eMMC/SD storage.
* **Open Source Core**: The Rules Engine and Normalization logic are public-facing to ensure security auditability.


