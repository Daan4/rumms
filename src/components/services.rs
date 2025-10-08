/// This module defines the set of MMS services.

// Connection setup.
pub trait Initiate {
    
}

// Reject fauly request.
pub trait Reject {

}

// Orderly teardown of connection; waiting requests are still answered.
pub trait Conclude {

}

// Abrupt teardown of connection; waiting requests are deleted.
pub trait Abort {

}

// Cancel request in queue.
pub trait Cancel {

}

// Get the status unsolicited.
pub trait UnsolicitedStatus {

}

// Get the status explicitly requested.
pub trait Status {

}

// Return the name of all MMS objects of a given type.
pub trait GetNameList {

}

// Supply the identifying attributes of a VMD (vendor name, model name, revision).
pub trait Identify {

}

// Change the name of an object.
pub trait Rename {

}

pub trait GetCapabilityList {

}

pub trait Read {

}

pub trait Write {

}

pub trait InformationReport {

}

pub trait GetVariableAccessAttributes {

}

pub trait DefineNamedVariable {

}

pub trait DefineScatteredAccess {

}

pub trait GetScatteredAccessAttributes {

}

pub trait DeleteVariableAccess {

}

pub trait DefineNamedVariableList {

}

pub trait GetNamedVariableListAttributes {

}

pub trait DeleteNamedVariableList {

}

pub trait DefineNamedType {

}

pub trait GetNamedTypeAttributes {

}

pub trait DeleteNamedType {

}

pub trait Output {

}

pub trait Input {

}

pub trait TakeControl {

}

pub trait RelinquishControl {

}

pub trait DefineSemaphore {

}

pub trait DeleteSemaphore {

}

pub trait ReportSemaphoreStatus {

}

pub trait ReportPoolSemaphoreStatus {

}

pub trait ReportSemaphoreEntryStatus {

}

pub trait AttachToSemaphore {

}

// Start the Domain download sequence.
pub trait InitiateDownloadSequence {

}

// Download a segment of the Domain content.
pub trait DownloadSegment {

}

// Terminate the Domain download sequence.
pub trait TerminateDownloadSequence {

}

// Start the Domain upload sequence.
pub trait InitiateUploadSequence {

}

// Download a segment of the Domain content.
pub trait UploadSegment {

}

// Terminate the Domain upload sequence.
pub trait TerminateUploadSequence {

}

// Used by a VMD to request that a client perform a Domain download.
pub trait RequestDomainDownload {

}

// Used by a VMD to request that a client perform a Domain upload.
pub trait RequestDomainUpload {

}

// Tell a VMD to load domain content from a file (local to VMD or on external server).
pub trait LoadDomainContent {

}

// Tell a VMD to store domain content in a file (local to VMD or on external server).
pub trait StoreDomainContent {

}

// Delete an existing Domain, usually before initiating a download sequence.
pub trait DeleteDomain {

}

// Obtain the attributes of a domain.
pub trait GetDomainAttributes {


}

// Create a program invocation.
pub trait CreateProgramInvocation {

}

// Delete a program invocation.
pub trait DeleteProgramInvocation {

}

// Transfer the specified program invocation from idle to running state.
pub trait Start {

}

// Transfer the specified program invocation from running to stopped state.
pub trait Stop {

}

// Transfer the specified program invocation from stopped into running state.
pub trait Resume {

}

// Transfer the specified program invocation from runnined or stopped into idle state.
pub trait Reset {

}

// Transfer the specified program invocation from any state to unrunnable state.
pub trait Kill {

}

// Read all attributes of a program invocation.
pub trait GetProgramInvocationAttributes {

}

pub trait DefineEventCondition {

}

pub trait DeleteEventCondition {

}

pub trait GetEventConditionAttributes {

}

pub trait ReportEventConditionStatus {

}

pub trait AlterEventConditionMonitoring {

}

pub trait TriggerEvent {

}

pub trait DefineEventAction {

}

pub trait DeleteEventAction {

}

pub trait GetEventActionAttributes {

}

pub trait ReportEventActionStatus {

}

pub trait DefineEventEnrollment {

}

pub trait DeleteEventEnrollment {

}

pub trait AlterEventEnrollment {

}

pub trait ReportEventEnrollmentStatus {

}

pub trait GetEventEnrollmentAttributes {

}

pub trait AcknowledgeEventNotification {

}

pub trait AttachToEventCondition {

}

pub trait EventNotification {

}

pub trait GetAlarmSummary {

}

pub trait GetAlarmEnrollmentSummary {

}

pub trait ReadJournal {

}

pub trait WriteJournal {

}

pub trait InitializeJournal {

}

pub trait CreateJournal {

}

pub trait DeleteJournal {

}

pub trait ReportJournalStatus {

}