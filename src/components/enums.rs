/// This module defines the set of MMS enums.

pub enum LogicalStatus {
    StateChangesAllowed,
    NoStateChangesAllowed,
    LimitedServicesSupported,  // Only services with read access are supported in this state.
}

pub enum PhysicalStatus {
    Operational,
    PartiallyOperational,
    InoperableNeedsCommissioning,
}

pub enum DomainState {
    Loading,
    Complete,
    Incomplete,
    Ready,
    InUse,
}

pub enum ProgramInvocationState {
    Idle,
    Starting,
    Running,
    Stopping,
    Stopped,
    Resuming,
    Resetting,
    Unrunnable,
}

pub enum AccessMethod {
    Public,
}

pub enum ReferenceType {
    Named,
    Unnamed,
    Scattered,
}