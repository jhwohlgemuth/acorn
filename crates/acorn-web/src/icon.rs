use strum::EnumString;

#[derive(Clone, Copy, Debug, EnumString, Eq, PartialEq)]
#[strum(serialize_all = "kebab-case")]
pub(crate) enum IconName {
    Alert,
    Bars,
    Book,
    Bookmark,
    Bot,
    Building,
    Calendar,
    Chart,
    Check,
    ChevronDown,
    ChevronUp,
    Code,
    Columns,
    Compass,
    Copy,
    Database,
    Delete,
    Diff,
    Docs,
    Donut,
    Dots,
    Download,
    DroneFront,
    DroneTop,
    Edit,
    Expand,
    External,
    Eye,
    File,
    #[strum(serialize = "filecheck")]
    FileCheck,
    Fit,
    Flag,
    Fold,
    FolderOpen,
    FontBig,
    FontSmall,
    Format,
    Formula,
    Globe,
    Graph,
    GraphContributor,
    GraphOrganization,
    Help,
    History,
    Home,
    Image,
    Info,
    Input,
    Link,
    List,
    Markdown,
    Maximize,
    Menu,
    Minimize,
    Move,
    Output,
    Panel,
    PanelOpen,
    Pause,
    Planning,
    Play,
    Plus,
    Pointer,
    Portfolio,
    Reset,
    Rows,
    Save,
    Search,
    Settings,
    Shield,
    Shuffle,
    Size,
    SortAsc,
    SortDesc,
    SortId,
    SortTitle,
    Table,
    Upload,
    Users,
    Wrap,
    X,
    ZoomIn,
    ZoomOut,
    Unknown,
}
impl IconName {
    pub(crate) fn legacy_artwork(self) -> &'static str {
        match self {
            | Self::Alert => r#"<path d="m10.3 4-8 14a2 2 0 0 0 1.7 3h16a2 2 0 0 0 1.7-3l-8-14a2 2 0 0 0-3.4 0ZM12 9v4m0 4h.01"/>"#,
            | Self::Bars => r#"<path class="s" d="M4 3v18M4 6h15v3H4M4 11h10v3H4M4 16h6v3H4"/>"#,
            | Self::Book => {
                r#"<path class="s" d="M4 19.5A2.5 2.5 0 0 1 6.5 17H20V4H6.5A2.5 2.5 0 0 0 4 6.5Z" />
      <path class="s" d="M4 6.5v13M9 10l2 2 4-4" />"#
            }
            | Self::Bookmark => r#"<path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2Z"/>"#,
            | Self::Bot => {
                r#"<rect x="4" y="7" width="16" height="14" rx="3"/><path d="M12 3v4M2 12v5m20-5v5M9 17h6"/><circle cx="9" cy="12" r="1"/><circle cx="15" cy="12" r="1"/><circle cx="12" cy="2" r="1"/>"#
            }
            | Self::Building => r#"<path d="M3 21h18M5 21V5l7-3 7 3v16M9 8h1m4 0h1M9 12h1m4 0h1M9 16h1m4 0h1M11 21v-4h2v4"/>"#,
            | Self::Calendar => r#"<rect class="s" x="3" y="5" width="18" height="16" rx="2"/><path class="s" d="M3 10h18M8 3v4m8-4v4M8 14h3"/>"#,
            | Self::Chart => r#"<path d="M4 3v17h17M7 16l4-3 4-5 5-4" fill="none" stroke="currentColor" stroke-width="1.6" />"#,
            | Self::Check => r#"<circle cx="12" cy="12" r="9"/><path d="m8 12 3 3 5-6"/>"#,
            | Self::ChevronDown => r#"<path class="s" d="m6 9 6 6 6-6" />"#,
            | Self::ChevronUp => r#"<path class="s" d="m6 15 6-6 6 6" />"#,
            | Self::Code => r#"<path d="m8 7-5 5 5 5m8-10 5 5-5 5m-3-13-2 16"/>"#,
            | Self::Columns => {
                r#"<rect class="s" x="3" y="4" width="5" height="16" rx="1"/><rect class="s" x="9.5" y="4" width="5" height="11" rx="1"/><rect class="s" x="16" y="4" width="5" height="14" rx="1"/>"#
            }
            | Self::Compass => {
                r#"<circle class="s" cx="12" cy="12" r="9" />
      <path class="s" d="m16 8-2.5 5.5L8 16l2.5-5.5Z" />"#
            }
            | Self::Copy => {
                r#"<rect class="s" x="8" y="8" width="12" height="13" rx="2"/><path class="s" d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3"/>"#
            }
            | Self::Database => {
                r#"<ellipse class="s" cx="12" cy="5" rx="8" ry="3"/><path class="s" d="M4 5v14c0 1.7 3.6 3 8 3s8-1.3 8-3V5M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3"/>"#
            }
            | Self::Delete => {
                r#"<path class="s" d="M4 6h16M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2M6 6l1 14a1 1 0 0 0 1 1h8a1 1 0 0 0 1-1l1-14M10 11v6m4-6v6"/>"#
            }
            | Self::Diff => r#"<path class="s" d="M18 3v18M6 8V3M3 6l3-3 3 3M3 18l3 3 3-3M6 21v-5M15 7h6M15 17h6" />"#,
            | Self::Docs => r#"<path class="s" d="M2 4h6a4 4 0 0 1 4 4v13a3 3 0 0 0-3-3H2ZM22 4h-6a4 4 0 0 0-4 4v13a3 3 0 0 1 3-3h7Z" />"#,
            | Self::Donut => {
                r#"<circle class="s" cx="12" cy="12" r="9"/><circle class="s" cx="12" cy="12" r="4"/><path class="s" d="M12 3v5M20.500 15l-4.700-1.700"/>"#
            }
            | Self::Dots => r#"<circle cx="12" cy="5" r="1.4"/><circle cx="12" cy="12" r="3" fill="currentColor"/><circle cx="12" cy="19" r="1.4"/>"#,
            | Self::Download => {
                r#"<path d="M12 3v12m-5-5 5 5 5-5M4 16v5h16v-5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" />"#
            }
            | Self::DroneFront => r#"<path d="M2 7h7M15 7h7M5.5 7v4M18.5 7v4M5.5 11h13M9 11v4h6v-4M9.5 15 7 19m7.5-4 2.5 4"/>"#,
            | Self::DroneTop => {
                r#"<circle cx="6" cy="6" r="3.5"/><circle cx="18" cy="6" r="3.5"/><circle cx="6" cy="18" r="3.5"/><circle cx="18" cy="18" r="3.5"/><path d="M9.5 9.5h5v5h-5ZM6 6l3.5 3.5M18 6l-3.5 3.5M6 18l3.5-3.5M18 18l-3.5-3.5"/>"#
            }
            | Self::Edit => r#"<path class="s" d="M4 20h4L19.500 8.500a2.120 2.120 0 0 0-3-3L5 17ZM14.500 7.500l3 3"/>"#,
            | Self::Expand => r#"<path d="m8 6 4-4 4 4M12 2v7m-4 9 4 4 4-4m-4 4v-7M4 12h16"/>"#,
            | Self::External => r#"<path class="s" d="M14 3h7v7M21 3l-9 9M20 14v6a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h6"/>"#,
            | Self::Eye => {
                r#"<path class="s" d="M2 12c2.5-4 6-6 10-6s7.5 2 10 6c-2.5 4-6 6-10 6S4.5 16 2 12Z"/><circle class="s" cx="12" cy="12" r="2.5"/>"#
            }
            | Self::File => r#"<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6M8 13h8M8 17h5"/>"#,
            | Self::FileCheck => {
                r#"<path class="s" d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z" />
      <path class="s" d="M14 2v6h6M9 15l2 2 4-4" />"#
            }
            | Self::Fit => r#"<path d="M8 3H3v5m13-5h5v5M3 16v5h5m13-5v5h-5M9 12h6m-3-3v6"/>"#,
            | Self::Flag => r#"<path d="M4 15s1-1 4-1 5 2 8 2 4-1 4-1V3s-1 1-4 1-5-2-8-2-4 1-4 1Zm0 7v-7"/>"#,
            | Self::Fold => r#"<path d="m8 3 4 4 4-4m-4-1v5m-4 14 4-4 4 4m-4 1v-5M4 12h16"/>"#,
            | Self::FolderOpen => {
                r#"<path d="m6 14 1.5-2.9A2 2 0 0 1 9.24 10H20a2 2 0 0 1 1.94 2.5l-1.54 6a2 2 0 0 1-1.95 1.5H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h3.9a2 2 0 0 1 1.69.9l.81 1.2a2 2 0 0 0 1.67.9H18a2 2 0 0 1 2 2v2"/>"#
            }
            | Self::FontBig => r#"<path class="s" d="M2 19 8 5l6 14M4 14h8M18 18V7m-3 3 3-3 3 3"/>"#,
            | Self::FontSmall => r#"<path class="s" d="M2 19 8 5l6 14M4 14h8M18 7v11m-3-3 3 3 3-3"/>"#,
            | Self::Format => r#"<path d="M3 5h18M11 10h10M11 14h10M3 19h18M3 9l4 3-4 3"/>"#,
            | Self::Formula => r#"<path d="M18 5H6l6 7-6 7h12"/>"#,
            | Self::Globe => {
                r#"<circle cx="12" cy="12" r="9" fill="none" stroke="currentColor" stroke-width="1.5" />
      <ellipse cx="12" cy="12" rx="4" ry="9" fill="none" stroke="currentColor" stroke-width="1.5" />
      <path d="M3 12h18" stroke="currentColor" />"#
            }
            | Self::Graph => {
                r#"<path d="m7.4 8.5 8.5-3.5M7.4 10.3l8.5 7M18.5 7.5v9"/><circle cx="5" cy="9" r="2.5"/><circle cx="18.5" cy="5" r="2.5"/><circle cx="18.5" cy="19" r="2.5"/>"#
            }
            | Self::GraphContributor => r#"<circle cx="12" cy="8" r="3.5"/><path d="M4 21v-1.5a8 8 0 0 1 16 0V21"/>"#,
            | Self::GraphOrganization => r#"<path d="M2 9 12 3l10 6M3 9h18M4 21h16M6 11v8m4-8v8m4-8v8m4-8v8M2 21h20"/>"#,
            | Self::Help => {
                r#"<circle class="s" cx="12" cy="12" r="9" />
      <path class="s" d="M9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .9-1 1.6v.6M12 17h.01" />"#
            }
            | Self::History => r#"<path class="s" d="M3 12a9 9 0 1 0 2.6-6.4M3 4v5h5M12 7v5l3 2"/>"#,
            | Self::Home => r#"<path class="s" d="m3 10 9-7 9 7v10a1 1 0 0 1-1 1h-5v-7H9v7H4a1 1 0 0 1-1-1Z" />"#,
            | Self::Image => {
                r#"<rect class="s" x="3" y="3" width="18" height="18" rx="2" /><circle class="s" cx="9" cy="9" r="2" /><path class="s" d="m21 15-5-5L5 21" />"#
            }
            | Self::Info => {
                r#"<circle class="s" cx="12" cy="12" r="9" />
      <path class="s" d="M12 11v5M12 8h.01" />"#
            }
            | Self::Input => r#"<path class="s" d="M14 3h5a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2h-5M3 12h12m-5-5 5 5-5 5"/>"#,
            | Self::Link => {
                r#"<path d="m10 13 4-4m-6 6-2 2a3.5 3.5 0 0 1-5-5l4-4a3.5 3.5 0 0 1 5 0m4 1 2-2a3.5 3.5 0 0 1 5 5l-4 4a3.5 3.5 0 0 1-5 0"/>"#
            }
            | Self::List => r#"<path class="s" d="M8 6h13M8 12h13M8 18h13M3 6h.01M3 12h.01M3 18h.01" />"#,
            | Self::Markdown => r#"<path d="M3 17V7l4 5 4-5v10M17.500 7v10m-3.500-3.500 3.500 3.500 3.500-3.500"/>"#,
            | Self::Maximize => r#"<path class="s" d="M8 3H3v5m13-5h5v5M3 16v5h5m13-5v5h-5" />"#,
            | Self::Menu => r#"<path class="s" d="M4 6h16M4 12h16M4 18h16" />"#,
            | Self::Minimize => r#"<path class="s" d="M3 8h5V3m13 5h-5V3M3 16h5v5m13-5h-5v5" />"#,
            | Self::Move => r#"<path class="s" d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>"#,
            | Self::Output => r#"<path class="s" d="M10 3H5a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h5M9 12h12m-5-5 5 5-5 5"/>"#,
            | Self::Panel => {
                r#"<rect class="s" x="3" y="4" width="18" height="16" rx="2" />
      <path class="s" d="M9 4v16M14 8l-3 4 3 4" />"#
            }
            | Self::PanelOpen => r#"<rect class="s" x="3" y="4" width="18" height="16" rx="2" /><path class="s" d="M9 4v16m4-12 3 4-3 4" />"#,
            | Self::Pause => {
                r#"<rect class="s" x="6" y="4" width="4" height="16" rx="1"/><rect class="s" x="14" y="4" width="4" height="16" rx="1"/>"#
            }
            | Self::Planning => {
                r#"<path class="s" d="M3 6a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z"/><path class="s" d="m7 12 1.5 1.5L11 11m2 1h4m-10 4.5h10"/>"#
            }
            | Self::Play => r#"<path class="s" d="m8 4 12 8-12 8Z" />"#,
            | Self::Plus => r#"<path class="s" d="M12 5v14M5 12h14"/>"#,
            | Self::Pointer => r#"<circle cx="12" cy="12" r="3" fill="currentColor"/><path d="M12 3v3m0 12v3M3 12h3m12 0h3"/>"#,
            | Self::Portfolio => {
                r#"<rect class="s" x="3" y="3" width="7" height="7" rx="1" />
      <rect class="s" x="14" y="3" width="7" height="7" rx="1" />
      <rect class="s" x="3" y="14" width="7" height="7" rx="1" />
      <rect class="s" x="14" y="14" width="7" height="7" rx="1" />"#
            }
            | Self::Reset => r#"<path d="M3 12a9 9 0 1 0 3-6.7M3 3v5h5"/>"#,
            | Self::Rows => {
                r#"<rect class="s" x="3" y="4" width="18" height="4" rx="1"/><rect class="s" x="3" y="10" width="18" height="4" rx="1"/><rect class="s" x="3" y="16" width="18" height="4" rx="1"/>"#
            }
            | Self::Save => {
                r#"<path class="s" d="M4 3h14l3 3v14a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1Z"/><path class="s" d="M7 3v6h10V3M7 21v-9h10v9"/>"#
            }
            | Self::Search => {
                r#"<circle class="stroke" cx="11" cy="11" r="7" />
      <path class="stroke" d="m20 20-4-4" />"#
            }
            | Self::Settings => {
                r#"<circle class="s" cx="12" cy="12" r="3" />
      <path class="s" d="M19.4 15a1.7 1.7 0 0 0 .3 1.9l.1.1-2.8 2.8-.1-.1a1.7 1.7 0 0 0-1.9-.3 1.7 1.7 0 0 0-1 1.6v.2h-4V21a1.7 1.7 0 0 0-1-1.6 1.7 1.7 0 0 0-1.9.3l-.1.1L4.2 17l.1-.1a1.7 1.7 0 0 0 .3-1.9A1.7 1.7 0 0 0 3 14H2.8v-4H3a1.7 1.7 0 0 0 1.6-1 1.7 1.7 0 0 0-.3-1.9L4.2 7 7 4.2l.1.1A1.7 1.7 0 0 0 9 4.6a1.7 1.7 0 0 0 1-1.6v-.2h4V3a1.7 1.7 0 0 0 1 1.6 1.7 1.7 0 0 0 1.9-.3l.1-.1L19.8 7l-.1.1a1.7 1.7 0 0 0-.3 1.9 1.7 1.7 0 0 0 1.6 1h.2v4H21a1.7 1.7 0 0 0-1.6 1Z" />"#
            }
            | Self::Shield => {
                r#"<path class="s" d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10Z" />
      <path class="s" d="m9 12 2 2 4-4" />"#
            }
            | Self::Shuffle => r#"<path class="s" d="M16 3h5v5M4 20 21 3M21 16v5h-5M15 15l6 6M4 4l5 5" />"#,
            | Self::Size => {
                r#"<path fill="currentColor" stroke="none" d="M3 3h12v12H3z"/><path class="s" d="M3 3h18v18H3zM9 15v6M15 3v18M3 15h18M15 9h6"/>"#
            }
            | Self::SortAsc => r#"<path class="s" d="M7 20V4m-4 4 4-4 4 4M15 7h6m-6 5h5m-5 5h4"/>"#,
            | Self::SortDesc => r#"<path class="s" d="M7 4v16m-4-4 4 4 4-4M15 7h6m-6 5h5m-5 5h4"/>"#,
            | Self::SortId => r#"<path d="M5 9h14M5 15h14M10 3 8 21M16 3l-2 18"/>"#,
            | Self::SortTitle => r#"<path class="s" d="m3 20 5-16 5 16M5 14h6M16 6h5m-5 6h5m-5 6h5"/>"#,
            | Self::Table => {
                r#"<rect class="s" x="3" y="4" width="18" height="16" rx="2"/><path class="s" d="M3 9.500h18M3 14.700h18M10 9.500V20"/>"#
            }
            | Self::Upload => r#"<path d="M12 3v12"/><path d="m17 8-5-5-5 5"/><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/>"#,
            | Self::Users => {
                r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2m20 0v-2a4 4 0 0 0-3-3.87M16 3.13a4 4 0 0 1 0 7.75"/><circle cx="9" cy="7" r="4"/>"#
            }
            | Self::Wrap => r#"<path class="s" d="M3 6h18M3 10h12a4 4 0 0 1 0 8H9m3-3-3 3 3 3M3 14h5M3 18h3"/>"#,
            | Self::X => r#"<path class="s" d="M5 5l14 14M19 5 5 19"/>"#,
            | Self::ZoomIn => r#"<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5M10.5 7v7m-3.5-3.5h7"/>"#,
            | Self::ZoomOut => r#"<circle cx="10.5" cy="10.5" r="7"/><path d="m16 16 5 5M7 10.5h7"/>"#,
            | Self::Unknown => "",
        }
    }
    pub(crate) fn uswds_symbol(self) -> Option<&'static str> {
        match self {
            | Self::Alert => Some("warning"),
            | Self::Book | Self::Docs => Some("menu_book"),
            | Self::Bookmark => Some("bookmark"),
            | Self::Building | Self::GraphOrganization => Some("account_balance"),
            | Self::Calendar => Some("calendar_today"),
            | Self::Chart => Some("insights"),
            | Self::Check => Some("check_circle"),
            | Self::ChevronDown => Some("expand_more"),
            | Self::ChevronUp => Some("expand_less"),
            | Self::Code => Some("code"),
            | Self::Compass => Some("near_me"),
            | Self::Copy => Some("content_copy"),
            | Self::Database => Some("storage"),
            | Self::Delete => Some("delete"),
            | Self::Diff => Some("difference"),
            | Self::Dots => Some("more_vert"),
            | Self::Download => Some("file_download"),
            | Self::Edit => Some("edit"),
            | Self::Expand => Some("unfold_more"),
            | Self::External => Some("launch"),
            | Self::Eye => Some("visibility"),
            | Self::File => Some("file_present"),
            | Self::FileCheck => Some("verified"),
            | Self::Fit => Some("zoom_out_map"),
            | Self::Flag => Some("flag"),
            | Self::Fold => Some("unfold_less"),
            | Self::FolderOpen => Some("folder_open"),
            | Self::FontBig | Self::FontSmall => Some("format_size"),
            | Self::Format => Some("text_fields"),
            | Self::Globe => Some("public"),
            | Self::Graph => Some("share"),
            | Self::Help => Some("help_outline"),
            | Self::History => Some("update"),
            | Self::Home => Some("home"),
            | Self::Image => Some("image"),
            | Self::Info => Some("info"),
            | Self::Input => Some("login"),
            | Self::Link => Some("link"),
            | Self::List => Some("list"),
            | Self::Maximize => Some("fullscreen"),
            | Self::Menu => Some("menu"),
            | Self::Minimize => Some("fullscreen_exit"),
            | Self::Output => Some("logout"),
            | Self::Panel => Some("first_page"),
            | Self::PanelOpen => Some("last_page"),
            | Self::Pause => Some("pause"),
            | Self::Planning => Some("topic"),
            | Self::Play => Some("play_arrow"),
            | Self::Plus => Some("add"),
            | Self::Pointer => Some("my_location"),
            | Self::Portfolio => Some("grid_view"),
            | Self::Reset => Some("autorenew"),
            | Self::Search => Some("search"),
            | Self::Settings => Some("settings"),
            | Self::Shield => Some("verified_user"),
            | Self::Shuffle => Some("shuffle"),
            | Self::SortAsc => Some("arrow_upward"),
            | Self::SortDesc => Some("arrow_downward"),
            | Self::SortId => Some("label"),
            | Self::SortTitle => Some("sort_arrow"),
            | Self::Upload => Some("file_upload"),
            | Self::Users | Self::GraphContributor => Some("groups"),
            | Self::Wrap => Some("wrap_text"),
            | Self::X => Some("close"),
            | Self::ZoomIn => Some("zoom_in"),
            | Self::ZoomOut => Some("zoom_out"),
            | Self::Bars
            | Self::Bot
            | Self::Columns
            | Self::Donut
            | Self::DroneFront
            | Self::DroneTop
            | Self::Formula
            | Self::Markdown
            | Self::Move
            | Self::Rows
            | Self::Save
            | Self::Size
            | Self::Table
            | Self::Unknown => None,
        }
    }
}
