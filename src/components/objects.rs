/// This module defines the set of MMS objects.
use crate::components::enums::*;
use crate::components::services::*;
use crate::components::datatypes::*;

struct TypeDescription {
    value: MmsType,
    quality: Boolean,
    time: GeneralizedTime,
}

struct Address {
    numeric: Option<u32>,
    symbolic: Option<ObjectIdentifier>,
    unconstrained: Option<OctetString>,
}

pub struct Association {

}

// Virtual Manufacturing Device.
pub struct VMD {
    executive_function: String,
    vendor_name: String,
    model_name: String,
    revision: String,
    logical_status: LogicalStatus,
    physical_status: PhysicalStatus,
    capabilities: Vec<String>,
    program_invocations: Vec<ProgramInvocation>,
    domains: Vec<Domain>,
    transaction_objects: Vec<String>,
    upload_state_machines: Vec<String>,
    other_vmd_specific_objects: Vec<String>,
}

impl UnsolicitedStatus for VMD {

}

impl Status for VMD {

}

impl Identify for VMD {

}

impl GetNameList for VMD {

}

impl Rename for VMD {

}

pub struct UnnamedVariable {
    address: Address,
    mms_deletable: bool, // always false
    access_method: AccessMethod, // always public
    type_description: TypeDescription,
}

pub struct NamedVariable {

}

pub struct ScatteredAccess {

}

pub struct NamedVariableList {

}

pub struct NamedType {

}

pub struct OperatorStation {

}

pub struct Semaphore {

}

// A container representing a memory area in a VMD.
pub struct Domain {
    name: String,
    capabilities: Vec<String>,
    state: DomainState,
    assigned_application_association: String,
    mms_deletable: bool,
    sharable: bool,
    content: String,
    subordinate_objects: Vec<String>,
    program_invocations: Vec<ProgramInvocation>,
    upload_in_progress: bool,
    additional_detail: String,
}

impl InitiateDownloadSequence for Domain {

}

impl DownloadSegment for Domain{

}

impl TerminateDownloadSequence for Domain {

}

impl InitiateUploadSequence for Domain {

}

impl UploadSegment for Domain {

}

impl TerminateUploadSequence for Domain {

}

impl DeleteDomain for Domain {

}

impl GetDomainAttributes for Domain {

}

impl RequestDomainDownload for Domain {

}

impl RequestDomainUpload for Domain {

}

impl LoadDomainContent for Domain {

}

impl StoreDomainContent for Domain {

}   

pub struct ProgramInvocation {
    name: String,
    state: ProgramInvocationState,
    domains: Vec<Domain>,
    mms_deletable: bool,
    reusable: bool,
    monitor: bool,
    event_condition_reference: String,
    event_action_reference: String,
    event_enrollment_reference: String,
    execution_argument: String,
    additional_detail: String,
}

impl CreateProgramInvocation for ProgramInvocation {

}

impl DeleteProgramInvocation for ProgramInvocation {

}

impl Start for ProgramInvocation {

}

impl Stop for ProgramInvocation {

}

impl Resume for ProgramInvocation {

}

impl Reset for ProgramInvocation {

}

impl Kill for ProgramInvocation {

}

impl GetProgramInvocationAttributes for ProgramInvocation {

}

pub struct EventCondition {

}

pub struct EventAction {

}

pub struct EventEnrollment {

}

pub struct Journal {

}

pub struct JournalEntry {

}