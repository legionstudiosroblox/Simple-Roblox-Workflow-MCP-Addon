pub struct DeprecatedApi {
    pub pattern: &'static str,
    pub exclude: Option<&'static str>,
    pub name: &'static str,
    pub replacement: &'static str,
}

pub const DEPRECATED_APIS: &[DeprecatedApi] = &[
    DeprecatedApi {
        pattern: r"\bwait\s*\(",
        exclude: Some(r"task\.wait"),
        name: "wait()",
        replacement: "task.wait()",
    },
    DeprecatedApi {
        pattern: r"\bspawn\s*\(",
        exclude: Some(r"task\.spawn"),
        name: "spawn()",
        replacement: "task.spawn()",
    },
    DeprecatedApi {
        pattern: r"\bdelay\s*\(",
        exclude: Some(r"task\.delay"),
        name: "delay()",
        replacement: "task.delay()",
    },
    DeprecatedApi {
        pattern: r"\bypcall\s*\(",
        exclude: None,
        name: "ypcall()",
        replacement: "pcall()",
    },
    DeprecatedApi {
        pattern: r"[.:]connect\s*\(",
        exclude: None,
        name: ":connect()",
        replacement: ":Connect()",
    },
    DeprecatedApi {
        pattern: r"[.:]disconnect\s*\(",
        exclude: None,
        name: ":disconnect()",
        replacement: ":Disconnect()",
    },
    DeprecatedApi {
        pattern: r"\bLoadLibrary\s*\(",
        exclude: None,
        name: "LoadLibrary()",
        replacement: "Wally packages",
    },
    DeprecatedApi {
        pattern: r"\bBodyVelocity\b",
        exclude: None,
        name: "BodyVelocity",
        replacement: "LinearVelocity",
    },
    DeprecatedApi {
        pattern: r"\bBodyPosition\b",
        exclude: None,
        name: "BodyPosition",
        replacement: "AlignPosition",
    },
    DeprecatedApi {
        pattern: r"\bBodyGyro\b",
        exclude: None,
        name: "BodyGyro",
        replacement: "AlignOrientation",
    },
    DeprecatedApi {
        pattern: r"\bBodyAngularVelocity\b",
        exclude: None,
        name: "BodyAngularVelocity",
        replacement: "AngularVelocity",
    },
    DeprecatedApi {
        pattern: r"\bBodyForce\b",
        exclude: None,
        name: "BodyForce",
        replacement: "VectorForce",
    },
    DeprecatedApi {
        pattern: r"game\.Workspace\b",
        exclude: None,
        name: "game.Workspace",
        replacement: "workspace (global)",
    },
    DeprecatedApi {
        pattern: r"Lighting\.TimeOfDay\b",
        exclude: None,
        name: "Lighting.TimeOfDay",
        replacement: "Lighting.ClockTime",
    },
    DeprecatedApi {
        pattern: r"[.:]remove\s*\(",
        exclude: None,
        name: ":remove()",
        replacement: ":Destroy()",
    },
    DeprecatedApi {
        pattern: r"Instance\.new\s*\(.*,",
        exclude: None,
        name: "Instance.new(class, parent)",
        replacement: "Instance.new(class) then set .Parent last",
    },
    DeprecatedApi {
        pattern: r"Humanoid\.Jump\b",
        exclude: None,
        name: "Humanoid.Jump (property)",
        replacement: "Humanoid.JumpRequest event or Humanoid:ChangeState()",
    },
];
