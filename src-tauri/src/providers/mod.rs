use serde::Serialize;

/// Trait implemented by every AI provider so future browser-based AIs
/// (Claude, Antigravity, etc.) plug in without rewriting core logic.
pub trait AiProviderAdapter: Send + Sync {
    fn id(&self) -> &'static str;
    fn display_name(&self) -> &'static str;
    fn is_enabled(&self) -> bool;
    fn status_label(&self) -> &'static str;
    fn entry_url(&self) -> Option<&'static str>;
    #[allow(dead_code)]
    fn allowed_hosts(&self) -> &'static [&'static str];
    #[allow(dead_code)]
    fn window_title(&self, account_label: &str) -> String {
        format!("{} — {}", self.display_name(), account_label)
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInfo {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub status_label: String,
    pub entry_url: Option<String>,
}

struct MuseAdapter;
impl AiProviderAdapter for MuseAdapter {
    fn id(&self) -> &'static str {
        "muse"
    }
    fn display_name(&self) -> &'static str {
        "Muse"
    }
    fn is_enabled(&self) -> bool {
        true
    }
    fn status_label(&self) -> &'static str {
        "Active"
    }
    fn entry_url(&self) -> Option<&'static str> {
        Some("https://muse.ai")
    }
    fn allowed_hosts(&self) -> &'static [&'static str] {
        &["muse.ai", "www.muse.ai"]
    }
}

struct DisabledStubAdapter {
    id: &'static str,
    name: &'static str,
}

impl AiProviderAdapter for DisabledStubAdapter {
    fn id(&self) -> &'static str {
        self.id
    }
    fn display_name(&self) -> &'static str {
        self.name
    }
    fn is_enabled(&self) -> bool {
        false
    }
    fn status_label(&self) -> &'static str {
        "Coming later"
    }
    fn entry_url(&self) -> Option<&'static str> {
        None
    }
    fn allowed_hosts(&self) -> &'static [&'static str] {
        &[]
    }
}

static MUSE: MuseAdapter = MuseAdapter;
static CLAUDE: DisabledStubAdapter = DisabledStubAdapter {
    id: "claude",
    name: "Claude",
};
static ANTIGRAVITY: DisabledStubAdapter = DisabledStubAdapter {
    id: "antigravity",
    name: "Antigravity",
};
static OTHER: DisabledStubAdapter = DisabledStubAdapter {
    id: "other",
    name: "Other AIs",
};

static ALL_ADAPTERS: [&dyn AiProviderAdapter; 4] = [&MUSE, &CLAUDE, &ANTIGRAVITY, &OTHER];

pub fn all_adapters() -> &'static [&'static dyn AiProviderAdapter] {
    &ALL_ADAPTERS
}

pub fn find_adapter(provider_id: &str) -> Option<&'static dyn AiProviderAdapter> {
    all_adapters()
        .iter()
        .copied()
        .find(|adapter| adapter.id() == provider_id)
}

pub fn list_provider_info() -> Vec<ProviderInfo> {
    all_adapters()
        .iter()
        .map(|a| ProviderInfo {
            id: a.id().to_string(),
            name: a.display_name().to_string(),
            enabled: a.is_enabled(),
            status_label: a.status_label().to_string(),
            entry_url: a.entry_url().map(str::to_string),
        })
        .collect()
}
