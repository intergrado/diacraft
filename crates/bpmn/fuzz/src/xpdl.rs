//! The law of the XPDL reader for any bytes, and the packages the fuzzer's bytes stand for. The crate's tests hold it to files of their own (`integration-tests/crates/bpmn/it/xpdl/any.rs`).

use diacraft_bpmn::{ErrorKind, xpdl};

/// The namespaces of the four versions, the oldest first.
const SPACES: [&str; 4] = [
    "http://www.wfmc.org/2002/XPDL1.0",
    "http://www.wfmc.org/2004/XPDL2.0alpha",
    "http://www.wfmc.org/2008/XPDL2.1",
    "http://www.wfmc.org/2009/XPDL2.2",
];

/// The pieces a byte below their number stands for: elements of every kind, whose ids are few so that references meet, and tags that open and close.
pub const PIECES: &[&str] = &[
    "<Pools><Pool Id=\"P\" Process=\"p\"><Lanes><Lane Id=\"L\" Name=\"l\"/><Lane Id=\"M\" ParentLane=\"L\"/></Lanes></Pool></Pools>",
    "<Pools><Pool Id=\"p\" Process=\"p\" BoundaryVisible=\"0\"><Lanes><Lane Id=\"L\"/></Lanes></Pool><Pool Id=\"R\" Process=\"q\" Orientation=\"VERTICAL\"/></Pools>",
    "<Pools><Pool Id=\"P\"><Lanes><Lane Id=\"L\"><NestedLane LaneId=\"M\"/></Lane><Lane Id=\"M\"><NestedLane LaneId=\"L\"/></Lane></Lanes></Pool></Pools>",
    "<Participants><Participant Id=\"P\" Name=\"x\"/></Participants>",
    "<DataStores><DataStore Id=\"D\" Name=\"d\"/></DataStores>",
    "<GlobalActivities><GlobalActivity Id=\"a\"><Task><TaskUser/></Task></GlobalActivity></GlobalActivities>",
    "<Pages><Page Id=\"1\" Name=\"One\"/><Page Id=\"1\"/></Pages>",
    "<PackageHeader><XPDLVersion>1.0</XPDLVersion><LayoutInfo PixelsPerMillimeter=\"inf\"/></PackageHeader>",
    "<MessageFlows><MessageFlow Id=\"m\" Source=\"a\" Target=\"P\" MarkerVisible=\"INITIATING\"/><MessageFlow Source=\"R\" Target=\"M\"/></MessageFlows>",
    "<Associations><Association Id=\"m\" Source=\"n\" Target=\"f\" AssociationDirection=\"From\"/><Association Source=\"m\" Target=\"m\"/></Associations>",
    "<Artifacts><Artifact Id=\"n\" ArtifactType=\"Annotation\" Name=\"look\"/><Artifact Id=\"a\" ArtifactType=\"Group\" Group=\"g\"/><Artifact/></Artifacts>",
    "<Artifacts><Artifact Id=\"o\" ArtifactType=\"DataObject\"><DataObject Name=\"o\" State=\"s\"/></Artifact></Artifacts>",
    "<WorkflowProcesses><WorkflowProcess Id=\"p\" Name=\"P\">",
    "<WorkflowProcesses><WorkflowProcess Id=\"q\"><Description>why</Description>",
    "</WorkflowProcess></WorkflowProcesses>",
    "<ActivitySets><ActivitySet Id=\"s\" AdHoc=\"1\">",
    "<ActivitySets><ActivitySet Id=\"a\" TriggeredByEvent=\"true\">",
    "</ActivitySet></ActivitySets>",
    "<Activities>",
    "</Activities>",
    "<Activity Id=\"a\" Name=\"A\"/>",
    "<Activity Id=\"b\"><Implementation><Task><TaskReference TaskRef=\"a\"/></Task></Implementation></Activity>",
    "<Activity Id=\"a\"><Implementation><Reference ActivityId=\"b\"/></Implementation><Loop LoopType=\"MultiInstance\"/></Activity>",
    "<Activity Id=\"b\"><Implementation><SubFlow Id=\"q\" View=\"EXPANDED\"/></Implementation></Activity>",
    "<Activity Id=\"a\"><Implementation><GlobalActivityReference GlobalActivityId=\"a\"/></Implementation></Activity>",
    "<Activity Id=\"b\"><BlockActivity ActivitySetId=\"s\" View=\"EXPANDED\"/><Transaction/></Activity>",
    "<Activity Id=\"a\"><BlockActivity BlockId=\"a\"/></Activity>",
    "<Activity Id=\"g\"><Route GatewayType=\"Complex\"/><TransitionRestrictions><TransitionRestriction><Split Type=\"XOREVENT\"/></TransitionRestriction></TransitionRestrictions></Activity>",
    "<Activity Id=\"b\"><TransitionRestrictions><TransitionRestriction><Split Type=\"OR\"/><Join/></TransitionRestriction></TransitionRestrictions></Activity>",
    "<Activity Id=\"a\"><Event><StartEvent Trigger=\"Timer\"/></Event></Activity>",
    "<Activity Id=\"e\"><Event><IntermediateEvent Trigger=\"Error\" Target=\"a\"/></Event></Activity>",
    "<Activity Id=\"e\"><Event><IntermediateEvent Target=\"e\"/></Event></Activity>",
    "<Activity Id=\"b\"><Event><EndEvent Result=\"?\"/></Event><NodeGraphicsInfos><NodeGraphicsInfo LaneId=\"M\" PageId=\"1\" ToolId=\"t\" Width=\"-1\" Height=\"x\"><Coordinates XCoordinate=\"1e9\" YCoordinate=\"2\"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity>",
    "<Activity Id=\"a\"><NodeGraphicsInfos><NodeGraphicsInfo LaneId=\"L\" IsVisible=\"false\"/><NodeGraphicsInfo LaneId=\"none\"/></NodeGraphicsInfos></Activity>",
    "<Transitions><Transition Id=\"f\" From=\"a\" To=\"b\"><Condition>x</Condition></Transition><Transition Id=\"h\" From=\"b\" To=\"a\"/></Transitions>",
    "<Transitions><Transition Id=\"f\" From=\"a\" To=\"a\"><Condition Type=\"OTHERWISE\"/><ConnectorGraphicsInfos><ConnectorGraphicsInfo><Coordinates XCoordinate=\"1\" YCoordinate=\"2\"/><Coordinates/></ConnectorGraphicsInfo></ConnectorGraphicsInfos></Transition></Transitions>",
    "<DataObjects><DataObject Id=\"o\" Name=\"O\"/></DataObjects>",
    "<DataStoreReferences><DataStoreReference Id=\"r\" DataStoreRef=\"D\"/><DataStoreReference Id=\"r\" DataStoreRef=\"o\"/></DataStoreReferences>",
    "<DataInputOutputs><DataInput Id=\"i\"/><DataOutput Id=\"o\"/></DataInputOutputs>",
    "<DataAssociations><DataAssociation Id=\"z\" From=\"r\" To=\"a\"/><DataAssociation From=\"a\" To=\"b\"/></DataAssociations>",
    "<ExtendedAttributes><ExtendedAttribute Name=\"n\" Value=\"v\"/></ExtendedAttributes>",
    "<DataFields><DataField Id=\"a\"/></DataFields>",
    "<ActivitySets><ActivitySet Id=\"s\"><Activities><Activity Id=\"x\"><BlockActivity ActivitySetId=\"a\"/></Activity></Activities></ActivitySet><ActivitySet Id=\"a\" AdHoc=\"1\"><Activities><Activity Id=\"a\"><BlockActivity ActivitySetId=\"s\"/></Activity></Activities></ActivitySet></ActivitySets>",
    "<Activities><Activity Id=\"b\"/><Activity Id=\"b\"><BlockActivity ActivitySetId=\"s\"/></Activity></Activities>",
    "<WorkflowProcesses><WorkflowProcess Id=\"q\"><Activities><Activity Id=\"a\"/><Activity Id=\"b\"/></Activities></WorkflowProcess></WorkflowProcesses>",
    "<Activities><Activity Id=\"a\"><Implementation/><NodeGraphicsInfos><NodeGraphicsInfo Width=\"100\" Height=\"80\" LaneId=\"L\"><Coordinates XCoordinate=\"90\" YCoordinate=\"40\"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity></Activities>",
    "<Activities><Activity Id=\"b\"><BlockActivity ActivitySetId=\"s\" View=\"EXPANDED\"/><NodeGraphicsInfos><NodeGraphicsInfo ToolId=\"t\" Width=\"300\" Height=\"200\"><Coordinates XCoordinate=\"-50\" YCoordinate=\"0.5\"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity></Activities>",
    "<ActivitySets><ActivitySet Id=\"s\"><Activities><Activity Id=\"i\"><Event><IntermediateEvent Target=\"a\"/></Event><NodeGraphicsInfos><NodeGraphicsInfo><Coordinates XCoordinate=\"20\" YCoordinate=\"20\"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity></Activities></ActivitySet></ActivitySets>",
    "<Pools><Pool Id=\"P\" Process=\"p\"><Lanes><Lane Id=\"L\"><NodeGraphicsInfos><NodeGraphicsInfo Width=\"600\" Height=\"150\"><Coordinates XCoordinate=\"30\" YCoordinate=\"0\"/></NodeGraphicsInfo></NodeGraphicsInfos></Lane><Lane Id=\"M\"/></Lanes><NodeGraphicsInfos><NodeGraphicsInfo Width=\"640\" Height=\"310\"><Coordinates XCoordinate=\"10\" YCoordinate=\"10\"/></NodeGraphicsInfo></NodeGraphicsInfos></Pool></Pools>",
    "<Associations><Association Id=\"y\"><ConnectorGraphicsInfos><ConnectorGraphicsInfo><Coordinates XCoordinate=\"95\" YCoordinate=\"45\"/><Coordinates XCoordinate=\"1000000\" YCoordinate=\"-1000000\"/></ConnectorGraphicsInfo></ConnectorGraphicsInfos></Association></Associations>",
    "<PackageHeader><LayoutInfo PixelsPerMillimeter=\"2.8346457\"/></PackageHeader>",
    "<Pages><Page Id=\"1\" Name=\"One\"/><Page Id=\"2\" Name=\"Two\"/></Pages>",
    "<Activities><Activity Id=\"a\"><NodeGraphicsInfos><NodeGraphicsInfo PageId=\"2\" Width=\"36\" Height=\"36\"><Coordinates XCoordinate=\"100\" YCoordinate=\"100\"/></NodeGraphicsInfo><NodeGraphicsInfo ToolId=\"t\" IsVisible=\"0\"><Coordinates XCoordinate=\"0\" YCoordinate=\"0\"/></NodeGraphicsInfo></NodeGraphicsInfos></Activity></Activities>",
    "<Transitions><Transition Id=\"f\" From=\"a\" To=\"b\"><ConnectorGraphicsInfos><ConnectorGraphicsInfo><Coordinates XCoordinate=\"190\" YCoordinate=\"80\"/><Coordinates XCoordinate=\"240\" YCoordinate=\"-20\"/></ConnectorGraphicsInfo></ConnectorGraphicsInfos></Transition></Transitions>",
    "<Pool/>",
    "<x:y xmlns:x=\"urn:x\"/>",
    "text &amp; more ",
];

/// The package `data` stands for. The first byte picks the version and the second what is round the rest: a piece for each byte below their number, else the byte.
pub fn package(data: &[u8]) -> Vec<u8> {
    let (head, rest) = data.split_at(data.len().min(2));
    let [version, place] = [0, 1].map(|at: usize| usize::from(head.get(at).copied().unwrap_or_default()));
    let space = SPACES.get(version % SPACES.len()).copied().unwrap_or_default();
    let (before, after) = match place % 3 {
        0 => ("", ""),
        1 => ("<WorkflowProcesses><WorkflowProcess Id=\"p\">", "</WorkflowProcess></WorkflowProcesses>"),
        _ => ("<WorkflowProcesses><WorkflowProcess Id=\"p\"><Activities>", "</Activities></WorkflowProcess></WorkflowProcesses>"),
    };
    let mut text = format!("<Package xmlns=\"{space}\">{before}").into_bytes();
    for byte in rest.iter().take(1_024) {
        match PIECES.get(usize::from(*byte)) {
            Some(piece) => text.extend_from_slice(piece.as_bytes()),
            None => text.push(*byte),
        }
    }
    text.extend_from_slice(after.as_bytes());
    text.extend_from_slice(b"</Package>");
    text
}

/// Reads the bytes themselves and the package that they stand for.
pub fn exercise(data: &[u8]) {
    check(data);
    check(&package(data));
}

/// Checks what holds for every file: that of [`check_read`](super::check_read), no file that starts with a document type is read, and one that is known by its root is not refused for
/// its root. → whether it was read.
pub fn check(bytes: &[u8]) -> bool {
    let found = super::check_read(xpdl::read, bytes);
    assert!(found.is_err() || !bytes.trim_ascii_start().starts_with(b"<!DOCTYPE"), "a document type is read");
    let is_refused_by_root = found.as_ref().is_err_and(|error| error.kind == ErrorKind::NotAModel);
    assert!(!(is_refused_by_root && xpdl::is_package(bytes)), "a package is told by its root and refused for it");
    found.is_ok()
}
