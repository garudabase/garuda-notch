use crate::platform::{COMPACT_HEIGHT, COMPACT_WIDTH, EXPANDED_HEIGHT, EXPANDED_WIDTH};
use gtk::cairo::{RectangleInt, Region};
use gtk::glib::translate::ToGlibPtr;
use gtk::prelude::{Cast, EventControllerExt, GestureExt, GtkWindowExt, WidgetExt};
use std::ffi::{c_char, c_int, c_void, CString};
use tauri::{Emitter, WebviewWindow};
use webkit2gtk::WebViewExt;

const LAYER_TOP: c_int = 2;
const EDGE_TOP: c_int = 2;
const KEYBOARD_NONE: c_int = 0;
const KEYBOARD_EXCLUSIVE: c_int = 1;

extern "C" {
    fn gtk_layer_is_supported() -> c_int;
    fn gtk_layer_init_for_window(window: *mut c_void);
    fn gtk_layer_set_layer(window: *mut c_void, layer: c_int);
    fn gtk_layer_set_anchor(window: *mut c_void, edge: c_int, anchor_to_edge: c_int);
    fn gtk_layer_set_exclusive_zone(window: *mut c_void, exclusive_zone: c_int);
    fn gtk_layer_set_namespace(window: *mut c_void, name_space: *const c_char);
    fn gtk_layer_set_keyboard_mode(window: *mut c_void, mode: c_int);
    fn gtk_layer_set_monitor(window: *mut c_void, monitor: *mut c_void);
}

fn apply_input_region_width(win: &gtk::Window, expanded: bool, compact_w: f64) {
    let cw = compact_w.clamp(COMPACT_WIDTH, EXPANDED_WIDTH);
    let rect = if expanded {
        RectangleInt::new(0, 0, EXPANDED_WIDTH as i32, EXPANDED_HEIGHT as i32)
    } else {
        let x = ((EXPANDED_WIDTH - cw) / 2.0) as i32;
        RectangleInt::new(x, 0, cw as i32, COMPACT_HEIGHT as i32)
    };
    let region = Region::create_rectangle(&rect);
    win.input_shape_combine_region(Some(&region));
}

pub fn set_compact_width(window: &WebviewWindow, width: f64) {
    if let Ok(gtk_win) = window.gtk_window() {
        let win: &gtk::Window = gtk_win.upcast_ref();
        apply_input_region_width(win, false, width);
    }
}

/// Initializes Wayland wlr-layer-shell on Linux at fixed expanded size with dynamic input region.
pub fn apply_native_hints(window: &WebviewWindow) {
    let _ = window.set_visible_on_all_workspaces(true);

    if let Ok(gtk_win) = window.gtk_window() {
        let win: &gtk::Window = gtk_win.upcast_ref();
        win.set_decorated(false);
        win.set_resizable(false);
        win.set_size_request(EXPANDED_WIDTH as i32, EXPANDED_HEIGHT as i32);
        win.resize(EXPANDED_WIDTH as i32, EXPANDED_HEIGHT as i32);
        let stash = ToGlibPtr::<*mut gtk::ffi::GtkWindow>::to_glib_none(win);
        let ptr: *mut c_void = stash.0 as *mut c_void;
        unsafe {
            if gtk_layer_is_supported() != 0 {
                gtk_layer_init_for_window(ptr);
                gtk_layer_set_layer(ptr, LAYER_TOP);
                gtk_layer_set_anchor(ptr, EDGE_TOP, 1);
                gtk_layer_set_exclusive_zone(ptr, 34);
                gtk_layer_set_keyboard_mode(ptr, KEYBOARD_NONE);
                if let Ok(ns) = CString::new("garuda-notch") {
                    gtk_layer_set_namespace(ptr, ns.as_ptr());
                }
            }
        }
        win.connect_realize(|w| {
            apply_input_region_width(w, false, COMPACT_WIDTH);
            if let Some(gdk_win) = w.window() {
                let cursor = gtk::gdk::Cursor::from_name(&w.display(), "default");
                gdk_win.set_cursor(cursor.as_ref());
            }
        });
        let w = window.clone();
        win.connect_leave_notify_event(move |_, ev| {
            if ev.detail() != gtk::gdk::NotifyType::Inferior {
                let _ = w.emit("notch://pointer-left", ());
            }
            gtk::glib::Propagation::Proceed
        });
        install_anti_zoom(window, win);
    }
}

fn block_zoom_event(ev: &gtk::gdk::Event) -> gtk::glib::Propagation {
    match ev.event_type() {
        gtk::gdk::EventType::TouchpadPinch => return gtk::glib::Propagation::Stop,
        gtk::gdk::EventType::Scroll => {
            if let Some(scroll) = ev.downcast_ref::<gtk::gdk::EventScroll>() {
                if scroll.state().contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                    return gtk::glib::Propagation::Stop;
                }
            }
        }
        gtk::gdk::EventType::KeyPress => {
            if let Some(key) = ev.downcast_ref::<gtk::gdk::EventKey>() {
                if key.state().contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                    let kv = key.keyval();
                    if matches!(
                        kv,
                        gtk::gdk::keys::constants::plus
                            | gtk::gdk::keys::constants::equal
                            | gtk::gdk::keys::constants::minus
                            | gtk::gdk::keys::constants::underscore
                            | gtk::gdk::keys::constants::_0
                            | gtk::gdk::keys::constants::KP_Add
                            | gtk::gdk::keys::constants::KP_Subtract
                            | gtk::gdk::keys::constants::KP_0
                    ) {
                        return gtk::glib::Propagation::Stop;
                    }
                }
            }
        }
        _ => {}
    }
    gtk::glib::Propagation::Proceed
}

fn attach_zoom_blocker_to_widget(w: &impl gtk::prelude::IsA<gtk::Widget>) {
    w.connect_event(|_, ev| block_zoom_event(ev));
    let zoom_gesture = gtk::GestureZoom::new(w);
    zoom_gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
    zoom_gesture.connect_begin(|g, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
    });
    zoom_gesture.connect_scale_changed(|g, _| {
        g.set_state(gtk::EventSequenceState::Claimed);
    });
    w.connect_destroy(move |_| {
        let _ = &zoom_gesture;
    });
}

fn install_anti_zoom(window: &WebviewWindow, win: &gtk::Window) {
    attach_zoom_blocker_to_widget(win);
    let _ = window.with_webview(|platform_wv| {
        let view = platform_wv.inner();
        view.set_zoom_level(1.0);
        view.connect_zoom_level_notify(|v| {
            if (v.zoom_level() - 1.0).abs() > 0.001 {
                v.set_zoom_level(1.0);
            }
        });
        attach_zoom_blocker_to_widget(&view);
    });
}

/// Updates Wayland input pass-through region and keyboard focus mode without resizing.
pub fn set_input_expanded(window: &WebviewWindow, expanded: bool, _exclusive: bool) {
    if let Ok(gtk_win) = window.gtk_window() {
        let win: &gtk::Window = gtk_win.upcast_ref();
        apply_input_region_width(win, expanded, COMPACT_WIDTH);
        let stash = ToGlibPtr::<*mut gtk::ffi::GtkWindow>::to_glib_none(win);
        let ptr: *mut c_void = stash.0 as *mut c_void;
        let mode = if expanded {
            KEYBOARD_EXCLUSIVE
        } else {
            KEYBOARD_NONE
        };
        unsafe {
            if gtk_layer_is_supported() != 0 {
                gtk_layer_set_keyboard_mode(ptr, mode);
            }
        }
        if expanded {
            let _ = window.set_focus();
        }
    }
}

pub fn list_monitors() -> Vec<String> {
    let mut out = vec!["Auto".to_string()];
    if let Ok(cmd) = std::process::Command::new("niri").args(["msg", "-j", "outputs"]).output() {
        if cmd.status.success() {
            if let Ok(serde_json::Value::Object(map)) = serde_json::from_slice(&cmd.stdout) {
                for key in map.keys() {
                    out.push(key.clone());
                }
            }
        }
    }
    out
}

pub fn set_monitor(window: &WebviewWindow, name: &str) {
    let Ok(gtk_win) = window.gtk_window() else { return };
    let win: &gtk::Window = gtk_win.upcast_ref();
    let win_stash = ToGlibPtr::<*mut gtk::ffi::GtkWindow>::to_glib_none(win);
    let win_ptr = win_stash.0 as *mut c_void;

    unsafe {
        if gtk_layer_is_supported() == 0 {
            return;
        }
        if name == "Auto" || name.trim().is_empty() {
            gtk_layer_set_monitor(win_ptr, std::ptr::null_mut());
            return;
        }
        let monitors = list_monitors();
        if let Some(pos) = monitors.iter().skip(1).position(|m| m == name) {
            if let Some(display) = gtk::gdk::Display::default() {
                if let Some(mon) = display.monitor(pos as i32) {
                    let mon_stash = ToGlibPtr::<*mut gtk::gdk::ffi::GdkMonitor>::to_glib_none(&mon);
                    gtk_layer_set_monitor(win_ptr, mon_stash.0 as *mut c_void);
                }
            }
        }
    }
}
