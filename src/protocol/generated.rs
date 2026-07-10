// GENERATED native Rust types + codec — do not edit.
#![allow(dead_code)]
use crate::cbor::{Cbor, DecodeError};

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum FeatureId {
    #[default] Base,
}
impl FeatureId {
    pub fn wire(self) -> i64 { match self {
        Self::Base => 0,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Base,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "FeatureId", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum EventKind {
    #[default] Accepted,
    Progress,
    Diagnostic,
    Result,
    Error,
    Cancelled,
}
impl EventKind {
    pub fn wire(self) -> i64 { match self {
        Self::Accepted => 0,
        Self::Progress => 1,
        Self::Diagnostic => 2,
        Self::Result => 3,
        Self::Error => 4,
        Self::Cancelled => 5,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Accepted,
        1 => Self::Progress,
        2 => Self::Diagnostic,
        3 => Self::Result,
        4 => Self::Error,
        5 => Self::Cancelled,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "EventKind", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum ActivityKind {
    #[default] Build,
    Run,
    Query,
    Affected,
}
impl ActivityKind {
    pub fn wire(self) -> i64 { match self {
        Self::Build => 0,
        Self::Run => 1,
        Self::Query => 2,
        Self::Affected => 3,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Build,
        1 => Self::Run,
        2 => Self::Query,
        3 => Self::Affected,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ActivityKind", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum QueryKind {
    #[default] Targets,
    Deps,
    Rdeps,
    Somepath,
}
impl QueryKind {
    pub fn wire(self) -> i64 { match self {
        Self::Targets => 0,
        Self::Deps => 1,
        Self::Rdeps => 2,
        Self::Somepath => 3,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Targets,
        1 => Self::Deps,
        2 => Self::Rdeps,
        3 => Self::Somepath,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "QueryKind", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum DiagCode {
    #[default] Note,
    Warning,
    Deprecation,
}
impl DiagCode {
    pub fn wire(self) -> i64 { match self {
        Self::Note => 0,
        Self::Warning => 1,
        Self::Deprecation => 2,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Note,
        1 => Self::Warning,
        2 => Self::Deprecation,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "DiagCode", value: v }),
    }) }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum ProtocolErrorCode {
    #[default] Ok,
    Unsupported,
    VersionMismatch,
    InvalidRequest,
    NotFound,
    Internal,
    UnknownRequest,
    BuildFailed,
}
impl ProtocolErrorCode {
    pub fn wire(self) -> i64 { match self {
        Self::Ok => 0,
        Self::Unsupported => 1,
        Self::VersionMismatch => 2,
        Self::InvalidRequest => 3,
        Self::NotFound => 4,
        Self::Internal => 5,
        Self::UnknownRequest => 6,
        Self::BuildFailed => 7,
    } }
    pub fn from_wire(v: i64) -> Result<Self, DecodeError> { Ok(match v {
        0 => Self::Ok,
        1 => Self::Unsupported,
        2 => Self::VersionMismatch,
        3 => Self::InvalidRequest,
        4 => Self::NotFound,
        5 => Self::Internal,
        6 => Self::UnknownRequest,
        7 => Self::BuildFailed,
        _ => return Err(DecodeError::UnknownEnum { enum_name: "ProtocolErrorCode", value: v }),
    }) }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Hello {
    pub protocol_min: i64,
    pub protocol_max: i64,
    pub client_version: String,
    pub features: Vec<FeatureId>,
    pub workspace_root: Option<String>,
    pub cookie: Option<Vec<u8>>,
}
impl Hello {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.protocol_min)),
            (2, Cbor::Int(self.protocol_max)),
            (3, Cbor::Text(self.client_version.clone())),
            (4, Cbor::Array(self.features.iter().map(|x| Cbor::Int(x.wire())).collect())),
            (5, match &self.workspace_root { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
            (6, match &self.cookie { Some(v) => Cbor::Bytes(v.clone()), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            protocol_min: c.try_get(1)?.try_int()?,
            protocol_max: c.try_get(2)?.try_int()?,
            client_version: c.try_get(3)?.try_text()?,
            features: c.try_get(4)?.try_array()?.iter().map(|x| Ok(FeatureId::from_wire(x.try_int()?)?)).collect::<Result<Vec<_>, DecodeError>>()?,
            workspace_root: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(v.try_text()?) } },
            cookie: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(v.try_bytes()?) } },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Welcome {
    pub protocol: i64,
    pub server_version: String,
    pub features: Vec<FeatureId>,
}
impl Welcome {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.protocol)),
            (2, Cbor::Text(self.server_version.clone())),
            (3, Cbor::Array(self.features.iter().map(|x| Cbor::Int(x.wire())).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            protocol: c.try_get(1)?.try_int()?,
            server_version: c.try_get(2)?.try_text()?,
            features: c.try_get(3)?.try_array()?.iter().map(|x| Ok(FeatureId::from_wire(x.try_int()?)?)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct BuildRequest {
    pub invocation_id: String,
    pub args: Vec<String>,
    pub cwd: String,
}
impl BuildRequest {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.invocation_id.clone())),
            (2, Cbor::Array(self.args.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (3, Cbor::Text(self.cwd.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            invocation_id: c.try_get(1)?.try_text()?,
            args: c.try_get(2)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            cwd: c.try_get(3)?.try_text()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct RunRequest {
    pub invocation_id: String,
    pub args: Vec<String>,
    pub cwd: String,
    pub run_args: Vec<String>,
}
impl RunRequest {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.invocation_id.clone())),
            (2, Cbor::Array(self.args.iter().map(|x| Cbor::Text(x.clone())).collect())),
            (3, Cbor::Text(self.cwd.clone())),
            (4, Cbor::Array(self.run_args.iter().map(|x| Cbor::Text(x.clone())).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            invocation_id: c.try_get(1)?.try_text()?,
            args: c.try_get(2)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
            cwd: c.try_get(3)?.try_text()?,
            run_args: c.try_get(4)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct QueryRequest {
    pub invocation_id: String,
    pub kind: QueryKind,
    pub args: Vec<String>,
}
impl QueryRequest {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.invocation_id.clone())),
            (2, Cbor::Int(self.kind.wire())),
            (3, Cbor::Array(self.args.iter().map(|x| Cbor::Text(x.clone())).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            invocation_id: c.try_get(1)?.try_text()?,
            kind: QueryKind::from_wire(c.try_get(2)?.try_int()?)?,
            args: c.try_get(3)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct AffectedRequest {
    pub files: Vec<String>,
}
impl AffectedRequest {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Array(self.files.iter().map(|x| Cbor::Text(x.clone())).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            files: c.try_get(1)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CancelRequest {
    pub invocation_id: String,
}
impl CancelRequest {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.invocation_id.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            invocation_id: c.try_get(1)?.try_text()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ShutdownRequest {
    pub drain: bool,
}
impl ShutdownRequest {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Bool(self.drain)),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            drain: c.try_get(1)?.try_bool()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct SubmitAck {
    pub invocation_id: String,
}
impl SubmitAck {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.invocation_id.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            invocation_id: c.try_get(1)?.try_text()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct CancelAck {
    pub invocation_id: String,
    pub accepted: bool,
}
impl CancelAck {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.invocation_id.clone())),
            (2, Cbor::Bool(self.accepted)),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            invocation_id: c.try_get(1)?.try_text()?,
            accepted: c.try_get(2)?.try_bool()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ShutdownAck {
    pub draining: bool,
}
impl ShutdownAck {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Bool(self.draining)),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            draining: c.try_get(1)?.try_bool()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Pong {
    pub token: Option<String>,
}
impl Pong {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, match &self.token { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            token: { let v = c.try_get(1)?; if v.is_null() { None } else { Some(v.try_text()?) } },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct VersionInfo {
    pub server_version: String,
    pub protocol: i64,
}
impl VersionInfo {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.server_version.clone())),
            (2, Cbor::Int(self.protocol)),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            server_version: c.try_get(1)?.try_text()?,
            protocol: c.try_get(2)?.try_int()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct NodeEvent {
    pub activity: ActivityKind,
    pub completed: Option<i64>,
    pub total: Option<i64>,
}
impl NodeEvent {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.activity.wire())),
            (2, match &self.completed { Some(v) => Cbor::Int(*v), None => Cbor::Null }),
            (3, match &self.total { Some(v) => Cbor::Int(*v), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            activity: ActivityKind::from_wire(c.try_get(1)?.try_int()?)?,
            completed: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(v.try_int()?) } },
            total: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(v.try_int()?) } },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct DiagBody {
    pub code: DiagCode,
    pub detail: Option<String>,
}
impl DiagBody {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.code.wire())),
            (2, match &self.detail { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            code: DiagCode::from_wire(c.try_get(1)?.try_int()?)?,
            detail: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(v.try_text()?) } },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ProtocolError {
    pub code: ProtocolErrorCode,
    pub detail: Option<String>,
}
impl ProtocolError {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.code.wire())),
            (2, match &self.detail { Some(v) => Cbor::Text(v.clone()), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            code: ProtocolErrorCode::from_wire(c.try_get(1)?.try_int()?)?,
            detail: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(v.try_text()?) } },
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct BuiltOutput {
    pub exec_path: String,
    pub host_path: String,
}
impl BuiltOutput {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Text(self.exec_path.clone())),
            (2, Cbor::Text(self.host_path.clone())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            exec_path: c.try_get(1)?.try_text()?,
            host_path: c.try_get(2)?.try_text()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ResultPayload {
    pub success: bool,
    pub outputs: Vec<BuiltOutput>,
}
impl ResultPayload {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Bool(self.success)),
            (2, Cbor::Array(self.outputs.iter().map(|x| x.to_cbor()).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            success: c.try_get(1)?.try_bool()?,
            outputs: c.try_get(2)?.try_array()?.iter().map(|x| BuiltOutput::from_cbor(x)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct ImpactSet {
    pub affected: Vec<String>,
}
impl ImpactSet {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Array(self.affected.iter().map(|x| Cbor::Text(x.clone())).collect())),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            affected: c.try_get(1)?.try_array()?.iter().map(|x| Ok(x.try_text()?)).collect::<Result<Vec<_>, DecodeError>>()?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Event {
    pub kind: EventKind,
    pub node: Option<NodeEvent>,
    pub diag: Option<DiagBody>,
    pub result: Option<ResultPayload>,
    pub error: Option<ProtocolError>,
    pub cancelled_at: Option<ActivityKind>,
}
impl Event {
    pub fn to_cbor(&self) -> Cbor {
        Cbor::Map(vec![
            (1, Cbor::Int(self.kind.wire())),
            (2, match &self.node { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (3, match &self.diag { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (4, match &self.result { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (5, match &self.error { Some(v) => v.to_cbor(), None => Cbor::Null }),
            (6, match &self.cancelled_at { Some(v) => Cbor::Int(v.wire()), None => Cbor::Null }),
        ])
    }
    pub fn from_cbor(c: &Cbor) -> Result<Self, DecodeError> {
        Ok(Self {
            kind: EventKind::from_wire(c.try_get(1)?.try_int()?)?,
            node: { let v = c.try_get(2)?; if v.is_null() { None } else { Some(NodeEvent::from_cbor(v)?) } },
            diag: { let v = c.try_get(3)?; if v.is_null() { None } else { Some(DiagBody::from_cbor(v)?) } },
            result: { let v = c.try_get(4)?; if v.is_null() { None } else { Some(ResultPayload::from_cbor(v)?) } },
            error: { let v = c.try_get(5)?; if v.is_null() { None } else { Some(ProtocolError::from_cbor(v)?) } },
            cancelled_at: { let v = c.try_get(6)?; if v.is_null() { None } else { Some(ActivityKind::from_wire(v.try_int()?)?) } },
        })
    }
}
