#![allow(non_snake_case)]
use std::ffi::c_int;

use crate::{
    haptics::{exposed::*, intiface},
    superblt::SUPERBLT,
    types::{cxx_bool, lua_State},
};

use log::{error};

#[allow(unused_variables)] // You can remove this if you actually plan to use the lua_State here
pub fn plugin_setup_lua(L: *mut lua_State) {}

pub fn plugin_init() {}

pub fn plugin_update() {}

pub fn plugin_push_lua(L: *mut lua_State) -> c_int {
    let superblt_instance = SUPERBLT.read().unwrap();

    superblt_instance.lua_newtable(L);

    superblt_instance.luaY_pushcfunction(L, connect_haptics, "connectHaptics");
    superblt_instance.luaY_pushcfunction(L, kill, "kill");
    superblt_instance.luaY_pushcfunction(L, ping, "ping");
    superblt_instance.luaY_pushcfunction(L, scan_start, "scanStart");
    superblt_instance.luaY_pushcfunction(L, scan_stop, "scanStop");
    superblt_instance.luaY_pushcfunction(L, list_devices, "listDevices");
    superblt_instance.luaY_pushcfunction(L, stop_all, "stopAll");
    superblt_instance.luaY_pushcfunction(L, vibrate, "vibrate");

    1
}

pub fn plugin_unload() -> cxx_bool {
    let kill_result = intiface::haptics_kill();
    if &kill_result != "Killing Haptics thread..." {
        error!("Failed to kill haptics thread: {}", kill_result);
        return 0;
    }
    return 1;
}