//! The integration tests, built as one binary: each test crate links egui and
//! friends statically, so one binary per file multiplied link time and disk use.

#![allow(
    clippy::duplicate_mod,
    reason = "each example includes the shared examples/common module"
)]
#![cfg_attr(
    not(debug_assertions),
    allow(
        unused_imports,
        dead_code,
        reason = "the release step builds without the debug-only tests these serve"
    )
)]

mod accordion;
mod accordion_example;
mod alert;
mod autosuggest;
mod badge;
mod blur_cause;
mod borrowed_app;
mod button_options;
mod caret;
mod ch;
mod chat_shell_demo;
mod children;
mod choice_cards;
mod choices;
mod clipboard;
mod clipboard_example;
mod collapsible;
mod combobox_parts;
mod combobox_sheet;
mod command_palette;
mod commands;
mod compile_fail;
mod continuity;
mod contract;
mod contract_gaps;
mod contrast;
mod control_size;
mod controls;
mod debug;
mod density;
mod dialog_surface;
mod disclosure;
mod dnd_gallery;
mod dnd_handle;
mod dnd_preview;
mod dnd_reorder;
mod dnd_zones;
mod docs_embed;
mod draw;
mod driver;
mod duplicate_key;
mod edits;
mod egui_look;
mod embeddable;
mod esc_owner;
mod escape_field;
mod expanded;
mod field_box;
mod field_focus;
mod field_focus_example;
mod field_text;
mod field_width;
mod focus;
mod focus_on_appear;
mod focus_options;
mod focus_select;
mod font_weights;
mod form;
mod form_demo;
mod fractions;
mod fuzz;
mod gallery;
mod handlers;
mod headless;
mod hello;
mod hit_route;
mod hover_anchored;
mod hover_card;
mod icons;
mod inert_look;
mod interaction;
mod invalid;
mod invisible;
mod kaolin_sidebar;
mod known_gaps_demo;
mod label_for;
mod layout;
mod layout_animation;
mod layout_dnd;
mod layout_focus;
mod layout_scroll;
mod layout_style;
mod line_clamp;
mod listbox_anchor;
mod long_list_example;
mod long_press;
#[cfg(feature = "snapshots")]
mod long_press_candidates;
mod markdown;
mod markdown_blocks;
mod menu;
mod menu_fit;
mod menu_link;
mod menu_offset;
mod menu_sheet;
mod menubar;
mod modal;
mod mount;
mod named_layouts;
mod nav_column;
mod nav_wrap;
mod navigation_menu;
mod nested_layouts;
mod node_controls;
mod notify;
mod number_readout;
mod numbers;
mod overlay;
mod overlay_input;
mod owned;
mod owned_choice;
mod owned_number;
mod page_scroll;
mod pop_out;
mod popup_style;
mod ports;
mod presence;
mod preset_styles;
mod press_bubble;
mod prims;
mod progress;
mod reduced_motion;
mod refused;
mod regions;
mod registry;
mod release;
mod reserve;
mod responsive_example;
mod ring_order;
mod roving;
mod rules;
#[cfg(feature = "screenshots")]
mod screenshot;
mod scroll;
mod scroll_extent;
mod scroll_keys;
mod scroll_padding;
mod scrollbar_none;
mod segmented_classes;
mod select;
mod selection;
mod separator;
mod shadow_pixels;
mod shared_options;
mod sheet;
mod sizing;
mod skeleton;
mod slider_header;
#[cfg(feature = "snapshots")]
mod snapshots;
mod spans;
mod splitter;
mod state;
mod state_stable;
mod style;
mod style_switch;
mod styled;
mod support;
mod swatch_picker;
mod sweep;
mod table;
mod table_columns;
mod tabs;
mod tabular_nums;
mod text_field_ring;
mod text_size;
mod theme_toggle;
mod todo_demo;
mod toggle_group;
mod tone;
mod tones;
mod tooltips;
mod touch_axes;
mod touch_scroll;
mod typed_range;
mod typeset;
mod underline;
mod value_widgets;
mod vlist;
mod vlist_keys_from;
mod vlist_nav;
mod vlist_ports;
#[cfg(debug_assertions)]
mod why;
mod widgets;
