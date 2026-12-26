//! egui user interface: screens, panels, canvas and dialogs.
//!
//! UI code never mutates documents itself. Panels return [`Command`]s that the app
//! executes through the editor layer.

pub mod animation_preview;
pub mod brushes;
pub mod canvas;
pub mod dialogs;
pub mod export_dialog;
pub mod extra_windows;
pub mod finder;
pub mod home;
pub mod icons;
pub mod keymap;
pub mod layers;
pub mod menu;
pub mod palette;
pub mod pointer;
pub mod settings;
pub mod shortcuts;
pub mod status;
pub mod text_editor;
pub mod timeline;
pub mod title_bar;
pub mod tool_options;
pub mod toolbar;
pub mod widgets;

use std::path::PathBuf;

use crate::core::selection::SelRect;
use crate::core::Rgba;
use crate::editor::{ToolKind, Transform};
use crate::export::ExportKind;

/// The right panel with colors and layers. Its minimum width fits every row, so the
/// contents never change it.
pub fn side_panel() -> egui::SidePanel {
    egui::SidePanel::right("side-panel")
        .frame(
            egui::Frame::new()
                .fill(crate::theme::panel())
                .inner_margin(egui::Margin::same(10)),
        )
        .resizable(true)
        .default_width(290.0)
        .width_range(284.0..=420.0)
}

/// Every user action that the app knows how to perform.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    NewDocument,
    Open,
    OpenPath(PathBuf),
    RemoveRecent(PathBuf),
    Save,
    SaveAs,
    ExportPng,
    CloseDocument,
    Exit,
    Undo,
    Redo,
    SetTool(ToolKind),
    SwapColors,
    AddPaletteColor,
    RemovePaletteColor(usize),
    ResetPalette,
    ToggleGrid,
    CenterCanvas,
    FitCanvas,
    ZoomIn,
    ZoomOut,
    ZoomActual,
    AddLayer,
    DeleteLayer,
    DuplicateLayer,
    MergeDown,
    /// Opacity and locks of a layer (one undo step).
    SetLayerProps(usize, crate::core::LayerProps),
    /// Opacity while its slider is dragged (no undo step yet).
    PreviewLayerOpacity(usize, u8),
    /// Slider released: record the change from the opacity it started at.
    CommitLayerOpacity(usize, u8),
    OpenCanvasSize,
    ResizeCanvas(u32, u32, crate::core::Anchor),
    /// Crop tool: cut the canvas to its frame.
    ApplyCrop,
    CancelCrop,
    CropToSelection,
    LayerUp,
    LayerDown,
    SelectLayer(usize),
    ToggleLayerVisibility(usize),
    BeginRenameLayer(usize),
    RenameLayer(usize, String),
    About,
    /// Help → Licenses: Kagero's and the third-party licenses.
    Licenses,
    /// File → Recover Projects…: crashed autosave copies.
    OpenRecovery,
    // Animation
    TogglePlayback,
    StopPlayback,
    FirstFrame,
    PrevFrame,
    NextFrame,
    SelectFrame(usize),
    AddFrame,
    DuplicateFrame,
    /// Asks for confirmation when the frame has content.
    DeleteFrame(usize),
    DeleteFrameConfirmed(usize),
    MoveFrameLeft(usize),
    MoveFrameRight(usize),
    SetFrameDuration(usize, u32),
    /// Opens the tag dialog for the selected frames (or the current one).
    NewTag,
    /// Opens the tag dialog for an existing tag.
    EditTag(usize),
    InsertTag(crate::core::FrameTag),
    UpdateTag(usize, crate::core::FrameTag),
    DeleteTag(usize),
    /// Jumps to the first frame of the previous / next tag.
    PrevTag,
    NextTag,
    ToggleOnionSkin,
    ExportAllFrames,
    // Workspace and services
    ToggleTimeline,
    ToggleSidePanel,
    OpenSettings(settings::SettingsTab),
    CheckForUpdates,
    /// Persist settings changed directly by a panel widget.
    SettingsChanged,
    // Selection and clipboard
    SelectAll,
    Deselect,
    InvertSelection,
    /// Edit → Use Selection as Brush.
    BrushFromSelection,
    /// Polygon tool: close the shape (Enter).
    FinishPolygon,
    /// Plugins menu: run a command (plugin id, command id).
    RunPlugin(String, String),
    /// Settings → Plugins.
    ManagePlugins,
    /// Image → Convert to Palette… (dialog), and the conversion itself.
    OpenConvertPalette,
    ConvertToPalette(crate::editor::PaletteScope),
    Copy,
    Cut,
    Paste,
    DeleteSelection,
    DuplicateSelection,
    Transform(Transform),
    /// Move the selected pixels (arrow keys, end of a drag).
    MoveSelection(i32, i32),
    /// Move only the selection outline.
    MoveSelectionOutline(i32, i32),
    SetSelection(Option<SelRect>),
    // Export
    OpenExport(ExportKind),
    // Palettes and colors
    SelectPalette(usize),
    NewPalette,
    DuplicatePalette,
    DeletePalette,
    RenamePalette(String),
    ImportPalette,
    ExportPalette,
    MovePaletteColor(usize, isize),
    CopyHex(Rgba),
    // Text tool
    PlaceText,
    CancelText,
    /// Text tool → Load Font….
    LoadFont,
    // Brush library
    SelectBrush(usize),
    RenameBrush(usize, String),
    DeleteBrush(usize),
    ManageBrushes,
    // View
    ToggleCustomGrid,
    ToggleTiledView,
    TogglePreviewWindow,
    ToggleReferenceWindow,
    OpenReference,
    FindCommand,
    /// Settings, on the page shown last.
    OpenSettingsAgain,
    // The website
    OpenSite,
    OpenPalettesSite,
    OpenDocs,
    UseColor(Rgba),
}
