//! Names of everything that Oakley, the browser assistant, can ask the workspace to do.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};

/// One action that Oakley can ask for.
///
/// The browser decides what an action does and offers it.
/// The assistant service relays only actions with one of these names.
/// Names that start with `acorn_` are WebMCP tools, which other agents in the browser can use too.
///### Example
/// ```
/// use acorn_schema::agent::CapabilityName;
///
/// assert_eq!(CapabilityName::OpenPage.to_string(), "open_page");
/// assert_eq!("acorn_diff_content".parse(), Ok(CapabilityName::AcornDiffContent));
/// assert!("run_shell".parse::<CapabilityName>().is_err());
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Display, EnumIter, EnumString, Eq, JsonSchema, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum CapabilityName {
    /// Assess metadata against the FAIR principles.
    AcornAssessFairMetadata,
    /// Measure how readable a text is.
    AcornCheckReadability,
    /// Compare growth rates in Big O notation.
    AcornCompareBigO,
    /// Convert metadata from one standard to another.
    AcornCrosswalkMetadata,
    /// Compare two texts.
    AcornDiffContent,
    /// Find persistent identifiers in a text.
    AcornDiscoverPersistentIdentifiers,
    /// Describe a metadata standard or browser storage as JSON Schema.
    AcornExportSchema,
    /// Format a metadata document.
    AcornFormatMetadata,
    /// Check one persistent identifier.
    AcornInspectPersistentIdentifier,
    /// Read ACRE metadata.
    AcornParseAcreMetadata,
    /// Validate metadata against a standard.
    AcornValidateMetadataStandard,
    /// Validate a research activity.
    AcornValidateResearchActivity,
    /// Validate a workspace settings file.
    AcornValidateWorkspaceSettings,
    /// Assess a research activity with ASPECT.
    AssessAspect,
    /// Close the details drawer.
    CloseDetails,
    /// Add a new file.
    CreateFile,
    /// Delete a loaded file.
    DeleteFile,
    /// Delete one of Oakley's notes.
    DeleteNote,
    /// Drop the unsaved changes of a file.
    DiscardChanges,
    /// Save a loaded file to the person's downloads.
    DownloadFile,
    /// Replace parts of a file.
    EditFile,
    /// List what is connected to a file or an entity.
    FindRelated,
    /// List the files with unsaved changes.
    ListChanges,
    /// List loaded files.
    ListFiles,
    /// Load the sample portfolio.
    LoadSample,
    /// Open a loaded file.
    OpenFile,
    /// Open a page of the workspace.
    OpenPage,
    /// Open a plan.
    OpenPlan,
    /// Start a presentation.
    Present,
    /// Read a loaded file.
    ReadFile,
    /// Read one of ACORN's prompt templates.
    ReadPrompt,
    /// Read one of ACORN's agent skills.
    ReadSkill,
    /// Rename a loaded file.
    RenameFile,
    /// Save the unsaved changes of a file.
    SaveFile,
    /// Save a note for later chats.
    SaveNote,
    /// Search the text of loaded files.
    SearchFiles,
    /// Change how the workspace looks.
    SetAppearance,
    /// Show an entity in the graph.
    ShowInGraph,
    /// Validate a research activity.
    ValidateFile,
    /// Replace the whole text of a file.
    WriteFile,
}

#[cfg(test)]
mod tests;
