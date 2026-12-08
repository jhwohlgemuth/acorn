//! Quantum computing paradigms and hardware definitions
use super::vendor::Vendor;
use crate::OneOrMany;
use acorn_core::prelude::alloc::{String, Vec};
use acorn_core::time::Nanoseconds;
use bon::Builder;
use derive_more::Display;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Logical operation executed on error-corrected qubits.
#[derive(Clone, Debug, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
pub enum LogicalOperation {
    /// Logical state preparation or initialization.
    Initialization,
    /// Logical measurement.
    Measurement,
    /// Logical identity/no-op.
    #[serde(alias = "identity", alias = "noop", alias = "no-op")]
    Identity,
    /// Reset qubits to a defined state.
    #[serde(alias = "reset")]
    Reset,
    /// Pauli operation (X, Y, or Z) when the specific axis is unspecified.
    #[serde(alias = "pauli")]
    Pauli,
    /// Logical Pauli-X operation.
    X,
    /// Logical Pauli-Y operation.
    Y,
    /// Logical Pauli-Z operation.
    Z,
    /// Hadamard.
    H,
    /// Phase (S) gate.
    S,
    /// Adjoint of the phase (S-dagger) gate.
    SDagger,
    /// Logical T gate (typically via magic state).
    T,
    /// Adjoint of the T (T-dagger) gate.
    TDagger,
    /// Arbitrary phase rotation.
    Phase,
    /// Arbitrary rotation around the X axis.
    RX,
    /// Arbitrary rotation around the Y axis.
    RY,
    /// Arbitrary rotation around the Z axis.
    RZ,
    /// Logical controlled-NOT.
    CNOT,
    /// Logical controlled-Z.
    CZ,
    /// Logical controlled phase gate.
    CPhase,
    /// Greenberger, Horne, Zeilinger state preparation or gate operation.
    GHZ,
    /// Swap gate.
    SWAP,
    /// Controlled-SWAP (Fredkin) gate.
    CSWAP,
    /// Logical iSWAP gate.
    ISwap,
    /// Logical square-root-of-SWAP gate.
    SqrtSWAP,
    /// Logical Toffoli (controlled-controlled-NOT) gate.
    Toffoli,
    /// Logical controlled-controlled-Z gate.
    CCZ,
    /// Magic state distillation or injection.
    MagicState,
    /// Another logical operation.
    #[display("{}", _0)]
    Other(String),
}
/// Chip or system model name for a quantum processing unit (QPU)
#[derive(Clone, Debug, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
pub enum Model {
    /// D-Wave Advantage (5000+ qubits)
    #[display("Advantage")]
    #[serde(alias = "advantage")]
    Advantage,
    /// D-Wave Advantage2
    #[display("Advantage2")]
    #[serde(alias = "advantage2", alias = "Advantage 2", alias = "advantage 2")]
    Advantage2,
    /// Rigetti Ankaa series
    #[display("Ankaa")]
    #[serde(alias = "ankaa")]
    Ankaa,
    /// Rigetti Aspen series
    #[display("Aspen")]
    #[serde(alias = "aspen")]
    Aspen,
    /// Google Bristlecone (72 qubits)
    #[display("Bristlecone")]
    #[serde(alias = "bristlecone")]
    Bristlecone,
    /// IBM Condor (1121 qubits)
    #[display("Condor")]
    #[serde(alias = "condor")]
    Condor,
    /// IBM Eagle (127 qubits)
    #[display("Eagle")]
    #[serde(alias = "eagle")]
    Eagle,
    /// IBM Falcon
    #[display("Falcon")]
    #[serde(alias = "falcon")]
    Falcon,
    /// IBM Flamingo
    #[display("Flamingo")]
    #[serde(alias = "flamingo")]
    Flamingo,
    /// Quantinuum H1 trapped ion processor
    #[display("H1")]
    #[serde(alias = "h1", alias = "H 1", alias = "h 1")]
    H1,
    /// Quantinuum H2 trapped ion processor
    #[display("H2")]
    #[serde(alias = "h2", alias = "H 2", alias = "h 2")]
    H2,
    /// IBM Heron (133 qubits)
    #[display("Heron")]
    #[serde(alias = "heron")]
    Heron,
    /// IBM Hummingbird
    #[display("Hummingbird")]
    #[serde(alias = "hummingbird")]
    Hummingbird,
    /// IonQ Aria
    #[display("IonQ Aria")]
    #[serde(alias = "IonQ Aria", alias = "ionq aria", alias = "aria", alias = "Aria")]
    IonQAria,
    /// IonQ Forte
    #[display("IonQ Forte")]
    #[serde(alias = "IonQ Forte", alias = "ionq forte", alias = "forte", alias = "Forte")]
    IonQForte,
    /// IonQ Harmony
    #[display("IonQ Harmony")]
    #[serde(alias = "IonQ Harmony", alias = "ionq harmony", alias = "harmony", alias = "Harmony")]
    IonQHarmony,
    /// IonQ Tempo
    #[display("IonQ Tempo")]
    #[serde(alias = "IonQ Tempo", alias = "ionq tempo", alias = "tempo", alias = "Tempo")]
    IonQTempo,
    /// IBM Osprey (433 qubits)
    #[display("Osprey")]
    #[serde(alias = "osprey")]
    Osprey,
    /// Google Sycamore (53/54 qubits)
    ///
    /// See [Quantum supremacy using a programmable superconducting processor](https://www.nature.com/articles/s41586-019-1666-5) for more information
    #[display("Sycamore")]
    #[serde(alias = "sycamore")]
    Sycamore,
    /// D-Wave 2000Q (2000 qubits)
    #[display("2000Q")]
    #[serde(alias = "2000q", alias = "2000Q")]
    TwoThousandQ,
    /// Google Willow (105 qubits)
    #[display("Willow")]
    #[serde(alias = "willow")]
    Willow,
    /// Other or unspecified quantum processor model
    #[display("{}", _0)]
    Other(String),
}
/// Whether a qubit count describes physical or logical qubits.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum QubitType {
    /// A physical qubit implemented by the processor technology.
    Physical,
    /// A logical qubit exposed after fault tolerance or encoding.
    Logical,
}
/// Quantum sensing regime classification used by hardware sensor modalities
///
/// Classical systems include mature technologies where measurement's quantum nature is inconsequential, such as radar and RF communications.
///
/// Hybrid systems sit at the classical/quantum boundary, where superposition and measurement are both essential, such as atom or light interferometry.
///
/// Deep systems represent the deep quantum regime where entanglement is essential to the expected advantage, as in quantum simulation/computing.
///
/// ### References
/// \[1\] J. Kitching et al., "Independent Panel Report for Technical Assessment of NASA and External Quantum Sensing Capabilities," 2023.
#[derive(Clone, Debug, Default, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
#[repr(u8)]
pub enum Regime {
    /// Classical domain technologies (ex., radar and RF communications) where the quantum nature of measurement is inconsequential.
    #[default]
    #[display("classical")]
    #[serde(alias = "classical")]
    Classical = 0,
    /// Classical/quantum boundary technologies (ex., atom interferometry and light interferometry with photon detection) where superposition and measurement both play an essential role.
    #[display("hybrid")]
    #[serde(alias = "hybrid")]
    Hybrid = 1,
    /// Deep quantum regime technologies where entanglement is essential for the promised quantum advantage.
    #[display("deep")]
    #[serde(alias = "deep")]
    Deep = 2,
}
/// Physical mechanism used to implement a quantum processor.
#[derive(Clone, Debug, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub enum Technology {
    /// Photons carry the quantum state.
    Photonic,
    /// Neutral atoms carry the quantum state.
    NeutralAtom,
    /// Superconducting circuits carry the quantum state.
    Superconducting,
    /// Trapped ions carry the quantum state.
    TrappedIon,
    // Spin states in semiconducturs carry the quantum state.
    Spin,
    // Topological states carry the quantum state.
    Topological,
    // Nitrogen-Vacancy (NV) centers carry the quantum state.
    NitrogenVacancyCenters,
    // Atoms in molecules via nuclear magnetic resonance carry the quantum state.
    NuclearMagneticResonance,
    // Engineered molecular spins carry the quantum state.
    Molecular,
    // Coherent oscillator pair states carry the quantum state.
    Bosonic,
    // Gottesman-Kitaev-Preskill continuous-variable modes carry the quantum state.
    GKP,
    /// Another physical mechanism.
    Other(String),
}
/// Qubit connectivity topology
#[derive(Clone, Debug, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
pub enum Topology {
    /// IBM heavy-hexagonal coupling map
    #[display("heavy-hex")]
    #[serde(alias = "heavy-hex", alias = "heavy_hex", alias = "heavyHex", alias = "heavyhex")]
    HeavyHex,
    /// All-to-all qubit connectivity (e.g., trapped ion systems)
    #[display("all-to-all")]
    #[serde(alias = "all-to-all", alias = "all_to_all", alias = "allToAll")]
    AllToAll,
    /// 2D grid or square lattice (e.g., Google Sycamore)
    #[display("grid")]
    #[serde(alias = "grid", alias = "square lattice", alias = "square_lattice", alias = "SquareLattice")]
    Grid,
    /// Ring topology
    #[display("ring")]
    #[serde(alias = "ring")]
    Ring,
    /// Linear chain topology
    #[display("linear chain")]
    #[serde(alias = "linear chain", alias = "linear_chain", alias = "LinearChain")]
    LinearChain,
    /// Star topology with a central coupler qubit
    #[display("star")]
    #[serde(alias = "star")]
    Star,
    /// D-Wave Pegasus graph topology
    ///
    /// See [What is the Pegasus Topology?](https://support.dwavesys.com/hc/en-us/articles/360054564874-What-Is-the-Pegasus-Topology) for more information
    #[display("Pegasus")]
    #[serde(alias = "pegasus")]
    Pegasus,
    /// D-Wave Chimera graph topology
    ///
    /// See [What is the Chimera Topology?](https://support.dwavesys.com/hc/en-us/articles/360003695354-What-Is-the-Chimera-Topology) for more information
    #[display("Chimera")]
    #[serde(alias = "chimera")]
    Chimera,
    /// Quantinuum Zyng topology
    #[display("Zyng")]
    #[serde(alias = "zyng")]
    Zyng,
    /// Other or unspecified topology
    #[display("{}", _0)]
    Other(String),
}
/// Logical gates used for fault-tolerant execution.
#[derive(Clone, Debug, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
#[display("operation: {operation}, duration: {duration:?}, resource cost: {resource_cost:?}")]
pub struct LogicalGate {
    pub operation: LogicalOperation,
    pub duration: Option<Nanoseconds>,
    pub resource_cost: Option<String>,
}
/// Logical error rates per operation.
#[derive(Clone, Debug, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
#[display("operation: {operation}, error rate: {error_rate}, protection level: {protection_level:?}")]
pub struct LogicalErrorRate {
    pub operation: String,
    pub error_rate: f64,
    pub protection_level: Option<String>,
}
/// Fault-tolerance protocol implementation specifics.
#[derive(Builder, Clone, Debug, Display, Deserialize, PartialEq, Serialize, JsonSchema)]
#[builder(start_fn = init)]
#[display(
    "syndrome extraction: {syndrome_extraction:?}, decoder: {decoder:?}, logical operations: {logical_operations:?}, noise assumptions: {noise_assumptions:?}"
)]
pub struct ProtocolDetails {
    pub syndrome_extraction: Option<String>,
    pub decoder: Option<String>,
    pub logical_operations: Option<String>,
    pub noise_assumptions: Option<String>,
}
/// Fault tolerance implemented by a quantum processor configuration.
#[derive(Builder, Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[builder(start_fn = init)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FaultTolerance {
    /// Error-correcting code family or construction, such as the surface code.
    pub code: String,
    /// Fault-tolerant implementation details, such as syndrome extraction, decoder, lattice surgery, and noise assumptions.
    pub protocol_details: Option<ProtocolDetails>,
    /// Number of usable logical qubits.
    pub logical_qubit_capacity: u32,
    /// Supported logical operations and their costs, such as gate time and resource requirements.
    pub logical_gate_set: Vec<LogicalGate>,
    /// Logical error rates, recorded by operation and protection level.
    pub logical_error_rates: Vec<LogicalErrorRate>,
    /// Duration of one complete error-correction cycle.
    pub logical_cycle_time: Nanoseconds,
    /// Physical qubits required per logical qubit at a stated target error rate.
    pub physical_qubits_per_logical_qubit: Option<f64>,
}
/// Configured quantum processing resources for a hardware requirement or platform.
#[derive(Builder, Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[builder(start_fn = init)]
#[serde(deny_unknown_fields)]
pub struct QuantumResource {
    /// Number of QPUs required, when applicable.
    pub count: Option<u32>,
    /// Chip or system model name.
    pub model: Option<Model>,
    /// Physical implementation technology.
    pub technology: Option<Technology>,
    /// Physical and logical qubit capacities, when known.
    #[builder(into)]
    pub qubits: Option<OneOrMany<Qubit>>,
    /// Configured fault tolerance, if any.
    pub fault_tolerance: Option<FaultTolerance>,
    /// Whether this resource is required.
    pub required: Option<bool>,
    /// Qubit connectivity topology.
    pub topology: Option<Topology>,
    /// Hardware vendor.
    pub vendor: Option<Vendor>,
}
/// A typed qubit capacity reported by a quantum processor.
#[derive(Builder, Clone, Debug, Deserialize, PartialEq, Serialize, JsonSchema)]
#[builder(start_fn = init)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Qubit {
    /// Whether the capacity counts physical or logical qubits.
    #[serde(rename = "type")]
    pub qubit_type: QubitType,
    /// Number of qubits of this type.
    pub count: u32,
}
