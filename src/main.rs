// Copyright 2023 System76 <info@system76.com>
// SPDX-License-Identifier: GPL-3.0-only

#![allow(clippy::single_match)]

use cctk::cosmic_protocols::toplevel_info::v1::client::zcosmic_toplevel_handle_v1::State as ToplevelState;
use cctk::sctk::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
use cctk::wayland_client::backend::ObjectId;
use cctk::wayland_client::protocol::wl_output;
use cctk::wayland_client::{Connection, Proxy};
use cctk::wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1;
use clap::Parser;
use cosmic::app::{Application, CosmicFlags};
use cosmic::core::Auto;
use cosmic::iced::event::wayland::{Event as WaylandEvent, LayerEvent, OutputEvent};
use cosmic::iced::keyboard::key::{Key, Named};
use cosmic::iced::platform_specific::shell::commands::layer_surface::destroy_layer_surface;
use cosmic::iced::runtime::platform_specific::wayland::CornerRadius;
use cosmic::iced::runtime::platform_specific::wayland::layer_surface::{
    IcedOutput, SctkLayerSurfaceSettings,
};
use cosmic::iced::window::Id as SurfaceId;
use cosmic::iced::{self, Subscription, Task};
use cosmic::surface::action::LiveSettings;
use cosmic::{cctk, dbus_activation};
use std::collections::HashMap;
use std::path::PathBuf;

mod backend;
mod config;
mod desktop_info;
mod utils;
mod view;
mod widgets;

use backend::{ExtForeignToplevelHandleV1, ExtWorkspaceHandleV1, ToplevelInfo};
use config::{APP_ID, CONFIG_VERSION, PeekSwitcherConfig};

#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Args {
    /// Cycle to the previous window instead of the next one.
    #[arg(long)]
    pub reverse: bool,
}

#[derive(Default, Debug, Clone)]
pub struct WorkspaceCommands;

#[allow(clippy::to_string_trait_impl)]
impl ToString for WorkspaceCommands {
    fn to_string(&self) -> String {
        "prev".to_string()
    }
}

static REVERSE_ACTION: WorkspaceCommands = WorkspaceCommands;

impl CosmicFlags for Args {
    type SubCommand = WorkspaceCommands;
    type Args = Vec<String>;

    fn action(&self) -> Option<&WorkspaceCommands> {
        self.reverse.then_some(&REVERSE_ACTION)
    }
}

#[derive(Clone, Debug)]
enum Msg {
    WaylandEvent(WaylandEvent),
    Wayland(backend::Event),
    Close,
    ActivateToplevel(ExtForeignToplevelHandleV1),
    CloseToplevel(ExtForeignToplevelHandleV1),
    UpdateToplevelIcon(String, Option<PathBuf>),
    SwitcherCycle(bool),
    SwitcherConfirm,
    HoverToplevelEnter(ObjectId),
    HoverToplevelExit(ObjectId),
    SwitcherConfig(PeekSwitcherConfig),
}

#[derive(Clone, Debug)]
struct Workspace {
    info: backend::Workspace,
}

impl Workspace {
    fn handle(&self) -> &ExtWorkspaceHandleV1 {
        &self.info.handle
    }

    fn is_active(&self) -> bool {
        self.info
            .state
            .contains(ext_workspace_handle_v1::State::Active)
    }
}

#[derive(Clone, Debug)]
struct Toplevel {
    handle: ExtForeignToplevelHandleV1,
    info: ToplevelInfo,
    img: Option<backend::CaptureImage>,
    icon: Option<PathBuf>,
}

#[derive(Clone)]
struct Output {
    handle: wl_output::WlOutput,
    name: String,
    width: i32,
    height: i32,
}

#[derive(Debug)]
struct LayerSurface {
    geometry: view::GridGeometry,
}

#[derive(Default)]
struct App {
    capture_filter: backend::CaptureFilter,
    layer_surfaces: HashMap<SurfaceId, LayerSurface>,
    outputs: Vec<Output>,
    workspaces: Vec<Workspace>,
    toplevels: Vec<Toplevel>,
    conn: Option<Connection>,
    visible: bool,
    wayland_cmd_sender: Option<calloop::channel::Sender<backend::Cmd>>,
    core: cosmic::app::Core,
    switcher_order: Vec<ExtForeignToplevelHandleV1>,
    switcher_selected: usize,
    switcher_output: Option<wl_output::WlOutput>,
    primary_output: Option<String>,
    mru_order: Vec<ExtForeignToplevelHandleV1>,
    hovered_toplevel: Option<ObjectId>,
    switcher_config: PeekSwitcherConfig,
    icon_cache: HashMap<String, Option<PathBuf>>,
}

impl App {
    fn workspace_is_active(&self, handle: &ExtWorkspaceHandleV1) -> bool {
        self.workspaces
            .iter()
            .find(|w| w.handle() == handle)
            .is_some_and(Workspace::is_active)
    }

    fn create_surface(
        &mut self,
        output: wl_output::WlOutput,
        geometry: view::GridGeometry,
    ) -> Task<cosmic::Action<Msg>> {
        let id = SurfaceId::unique();
        self.layer_surfaces
            .insert(id, LayerSurface { geometry });

        let r = cosmic::theme::active().cosmic().corner_radii.radius_m;
        let corners = CornerRadius {
            top_left: r[0] as u32,
            top_right: r[1] as u32,
            bottom_left: r[3] as u32,
            bottom_right: r[2] as u32,
        };

        let w = (geometry.panel_w.ceil() as u32).max(1);
        let h = (geometry.panel_h.ceil() as u32).max(1);

        cosmic::surface::surface_task::<Msg>(cosmic::surface::action::simple_layer_shell::<Msg>(
            move || LiveSettings {
                padding: None,
                corners: Some(corners),
                blur: None,
            },
            move || SctkLayerSurfaceSettings {
                id,
                keyboard_interactivity: KeyboardInteractivity::Exclusive,
                namespace: "cosmic-ext-peek-switcher".into(),
                layer: Layer::Top,
                size: Some((Some(w), Some(h))),
                output: IcedOutput::Output(output.clone()),
                anchor: Anchor::empty(),
                ..Default::default()
            },
            None::<fn() -> cosmic::Element<'static, cosmic::Action<Msg>>>,
        ))
    }

    fn show(&mut self) -> Task<cosmic::Action<Msg>> {
        if self.visible {
            return Task::none();
        }
        self.visible = true;

        let target = self
            .switcher_output
            .clone()
            .or_else(|| self.outputs.first().map(|o| o.handle.clone()));

        let cmd = match target {
            Some(output) => {
                let (out_w, out_h) = self
                    .outputs
                    .iter()
                    .find(|o| o.handle == output)
                    .map(|o| (o.width.max(640) as f32, o.height.max(480) as f32))
                    .unwrap_or((1920.0, 1080.0));
                let geom = view::compute_geometry(
                    self.switcher_order.len(),
                    out_w,
                    out_h,
                    &self.switcher_config,
                );
                self.create_surface(output, geom)
            }
            None => Task::none(),
        };
        self.update_capture_filter();
        cmd
    }

    fn hide(&mut self) -> Task<cosmic::Action<Msg>> {
        if !self.visible {
            return Task::none();
        }
        self.visible = false;
        self.update_capture_filter();
        self.switcher_output = None;
        self.hovered_toplevel = None;
        Task::batch(
            self.layer_surfaces
                .keys()
                .copied()
                .map(destroy_layer_surface),
        )
    }

    fn send_wayland_cmd(&self, cmd: backend::Cmd) {
        if let Some(sender) = self.wayland_cmd_sender.as_ref() {
            let _ = sender.send(cmd);
        }
    }

    fn detect_primary_output() -> Option<String> {
        let output = std::process::Command::new("cosmic-randr")
            .args(["list", "--kdl"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let mut current: Option<String> = None;
        for line in text.lines() {
            let l = line.trim();
            if let Some(rest) = l.strip_prefix("output \"") {
                current = rest.split('"').next().map(str::to_owned);
            } else if l.starts_with("xwayland_primary") && l.contains("#true") {
                return current;
            }
        }
        None
    }

    fn focused_output(&self) -> Option<wl_output::WlOutput> {
        self.toplevels
            .iter()
            .find(|t| t.info.state.contains(&ToplevelState::Activated))
            .and_then(|t| t.info.output.iter().next().cloned())
            .or_else(|| self.outputs.first().map(|o| o.handle.clone()))
    }

    fn record_mru(&mut self, handle: &ExtForeignToplevelHandleV1) {
        if self.mru_order.first() == Some(handle) {
            return;
        }
        self.mru_order.retain(|h| h != handle);
        self.mru_order.insert(0, handle.clone());
    }

    fn rebuild_switcher_order(&mut self) {
        let only_current = self.switcher_config.current_workspace_only;
        let target_output = self.switcher_output.as_ref();
        let mut items: Vec<&Toplevel> = self
            .toplevels
            .iter()
            .filter(|t| {
                if only_current
                    && let Some(out) = target_output
                    && !t.info.output.contains(out)
                {
                    return false;
                }
                t.info
                    .workspace
                    .iter()
                    .any(|w| self.workspace_is_active(w))
            })
            .collect();
        items.sort_by_key(|t| {
            let is_active = usize::from(!t.info.state.contains(&ToplevelState::Activated));
            let mru_idx = self
                .mru_order
                .iter()
                .position(|h| h == &t.handle)
                .unwrap_or(usize::MAX);
            (is_active, mru_idx)
        });
        self.switcher_order = items.iter().map(|t| t.handle.clone()).collect();
    }

    fn switcher_cycle(&mut self, reverse: bool) {
        let n = self.switcher_order.len();
        if n == 0 {
            return;
        }
        self.switcher_selected = if reverse {
            (self.switcher_selected + n - 1) % n
        } else {
            (self.switcher_selected + 1) % n
        };
    }

    fn switcher_activate(&mut self, reverse: bool) -> Task<cosmic::Action<Msg>> {
        if self.visible {
            self.switcher_cycle(reverse);
            return Task::none();
        }
        if self.primary_output.is_none() {
            self.primary_output = Self::detect_primary_output();
        }
        self.switcher_output = self
            .primary_output
            .as_deref()
            .and_then(|name| self.outputs.iter().find(|o| o.name == name))
            .map(|o| o.handle.clone())
            .or_else(|| self.focused_output());
        self.rebuild_switcher_order();
        let n = self.switcher_order.len();
        if n == 0 {
            return Task::none();
        }
        self.switcher_selected = if n < 2 {
            0
        } else if reverse {
            n - 1
        } else {
            1
        };
        self.show()
    }

    fn update_capture_filter(&mut self) {
        let mut capture_filter = backend::CaptureFilter::default();
        if self.visible && !self.switcher_config.icon_only_mode {
            capture_filter.toplevels_on_workspaces = self
                .workspaces
                .iter()
                .filter(|x| x.is_active())
                .map(|x| x.handle().clone())
                .collect();
        }
        self.capture_filter = capture_filter.clone();
        self.send_wayland_cmd(backend::Cmd::CaptureFilter(capture_filter));
    }
}

impl Application for App {
    type Message = Msg;
    type Executor = cosmic::SingleThreadExecutor;
    type Flags = Args;
    const APP_ID: &'static str = APP_ID;

    fn init(mut core: cosmic::app::Core, _flags: Self::Flags) -> (Self, Task<cosmic::Action<Msg>>) {
        core.set_app_type(cosmic::core::AppType::System);
        core.set_auto_blur(Auto::System | Auto::Popup | Auto::Window);
        let (_, switcher_config) = PeekSwitcherConfig::load();
        (
            Self {
                core,
                switcher_config,
                ..Default::default()
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Msg) -> Task<cosmic::Action<Msg>> {
        match message {
            Msg::WaylandEvent(evt) => match evt {
                WaylandEvent::Output(evt, output) => {
                    if self.conn.is_none()
                        && let Some(backend) = output.backend().upgrade()
                    {
                        self.conn = Some(Connection::from_backend(backend));
                    }
                    if matches!(evt, OutputEvent::Created(_) | OutputEvent::Removed) {
                        self.primary_output = None;
                    }
                    match evt {
                        OutputEvent::Created(Some(info)) => {
                            if let (Some((width, height)), Some(name)) =
                                (info.logical_size, info.name)
                            {
                                self.outputs.push(Output {
                                    handle: output,
                                    name,
                                    width,
                                    height,
                                });
                            }
                        }
                        OutputEvent::InfoUpdate(info) => {
                            if let Some(out) = self.outputs.iter_mut().find(|x| x.handle == output)
                            {
                                if let Some((width, height)) = info.logical_size {
                                    out.width = width;
                                    out.height = height;
                                }
                                if let Some(name) = info.name {
                                    out.name = name;
                                }
                            }
                        }
                        OutputEvent::Removed => {
                            self.outputs.retain(|x| x.handle != output);
                        }
                        OutputEvent::Created(None) => {}
                    }
                }
                WaylandEvent::Layer(LayerEvent::Done, _surface, id) => {
                    self.layer_surfaces.remove(&id);
                }
                _ => {}
            },
            Msg::Wayland(evt) => match evt {
                backend::Event::CmdSender(sender) => {
                    self.wayland_cmd_sender = Some(sender);
                    self.update_capture_filter();
                }
                backend::Event::Workspaces(workspaces) => {
                    self.workspaces = workspaces
                        .into_iter()
                        .map(|(_, info)| Workspace { info })
                        .collect();
                    self.update_capture_filter();
                }
                backend::Event::NewToplevel(handle, info) => {
                    let app_id = info.app_id.clone();
                    let (cached_icon, icon_task) =
                        if let Some(cached) = self.icon_cache.get(&app_id) {
                            (cached.clone(), Task::none())
                        } else {
                            let task = iced::Task::perform(
                                desktop_info::icon_for_app_id(app_id.clone()),
                                move |path| Msg::UpdateToplevelIcon(app_id.clone(), path),
                            )
                            .map(cosmic::Action::App);
                            (None, task)
                        };
                    if info.state.contains(&ToplevelState::Activated) {
                        self.record_mru(&handle);
                    } else if !self.mru_order.contains(&handle) {
                        self.mru_order.push(handle.clone());
                    }
                    self.toplevels.push(Toplevel {
                        icon: cached_icon,
                        handle,
                        info,
                        img: None,
                    });
                    #[cfg(not(feature = "mock-backend"))]
                    if self.visible {
                        return Task::batch([icon_task, self.hide()]);
                    }
                    return icon_task;
                }
                backend::Event::UpdateToplevel(handle, info) => {
                    let is_activated = info.state.contains(&ToplevelState::Activated);
                    let mut was_activated = false;
                    let mut task = Task::none();
                    let new_app_id = info.app_id.clone();
                    let cached_lookup = self.icon_cache.get(&new_app_id).cloned();
                    if let Some(toplevel) = self.toplevels.iter_mut().find(|t| t.handle == handle)
                    {
                        was_activated = toplevel.info.state.contains(&ToplevelState::Activated);
                        if toplevel.info.app_id != info.app_id {
                            if let Some(cached) = cached_lookup {
                                toplevel.icon = cached;
                            } else {
                                let app_id = info.app_id.clone();
                                task = iced::Task::perform(
                                    desktop_info::icon_for_app_id(app_id.clone()),
                                    move |path| Msg::UpdateToplevelIcon(app_id.clone(), path),
                                )
                                .map(cosmic::Action::App);
                            }
                        }
                        toplevel.info = info;
                    }
                    if is_activated && (!was_activated || !self.visible) {
                        self.record_mru(&handle);
                    }
                    return task;
                }
                backend::Event::CloseToplevel(handle) => {
                    self.mru_order.retain(|h| h != &handle);
                    if self.hovered_toplevel.as_ref() == Some(&handle.id()) {
                        self.hovered_toplevel = None;
                    }
                    self.toplevels.retain(|x| x.handle != handle);
                    if self.visible {
                        self.rebuild_switcher_order();
                        if self.switcher_order.is_empty() {
                            return self.hide();
                        }
                        if self.switcher_selected >= self.switcher_order.len() {
                            self.switcher_selected = self.switcher_order.len() - 1;
                        }
                    }
                }
                backend::Event::ToplevelCapture(handle, image) => {
                    if !self.switcher_config.icon_only_mode
                        && let Some(toplevel) =
                            self.toplevels.iter_mut().find(|t| t.handle == handle)
                        && self.capture_filter.toplevel_matches(&toplevel.info)
                    {
                        toplevel.img = Some(image);
                    }
                }
            },
            Msg::Close => return self.hide(),
            Msg::ActivateToplevel(handle) => {
                self.send_wayland_cmd(backend::Cmd::ActivateToplevel(handle));
                return self.hide();
            }
            Msg::CloseToplevel(handle) => {
                self.send_wayland_cmd(backend::Cmd::CloseToplevel(handle));
            }
            Msg::UpdateToplevelIcon(app_id, path) => {
                self.icon_cache.insert(app_id.clone(), path.clone());
                for toplevel in &mut self.toplevels {
                    if toplevel.info.app_id == app_id {
                        toplevel.icon = path.clone();
                    }
                }
            }
            Msg::SwitcherCycle(reverse) => {
                if self.visible {
                    self.switcher_cycle(reverse);
                }
            }
            Msg::SwitcherConfirm => {
                if self.visible {
                    if let Some(handle) = self.switcher_order.get(self.switcher_selected).cloned() {
                        self.send_wayland_cmd(backend::Cmd::ActivateToplevel(handle));
                    }
                    return self.hide();
                }
            }
            Msg::HoverToplevelEnter(id) => {
                self.hovered_toplevel = Some(id);
            }
            Msg::HoverToplevelExit(id) => {
                if self.hovered_toplevel == Some(id) {
                    self.hovered_toplevel = None;
                }
            }
            Msg::SwitcherConfig(cfg) => {
                let icon_changed = cfg.icon_only_mode != self.switcher_config.icon_only_mode;
                self.switcher_config = cfg;
                if icon_changed {
                    if self.switcher_config.icon_only_mode {
                        for toplevel in &mut self.toplevels {
                            toplevel.img = None;
                        }
                    }
                    self.update_capture_filter();
                }
            }
        }
        Task::none()
    }

    fn dbus_activation(&mut self, msg: dbus_activation::Message) -> Task<cosmic::Action<Msg>> {
        match msg.msg {
            dbus_activation::Details::Activate => self.switcher_activate(false),
            dbus_activation::Details::ActivateAction { action, .. } if action == "prev" => {
                self.switcher_activate(true)
            }
            _ => Task::none(),
        }
    }

    fn subscription(&self) -> Subscription<Msg> {
        let events = iced::event::listen_with(|evt, _, _| match evt {
            iced::Event::PlatformSpecific(iced::event::PlatformSpecific::Wayland(evt)) => {
                if !matches!(evt, WaylandEvent::RequestResize) {
                    Some(Msg::WaylandEvent(evt))
                } else {
                    None
                }
            }
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => Some(Msg::Close),
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: Key::Named(Named::Tab),
                modifiers,
                ..
            }) => Some(Msg::SwitcherCycle(modifiers.shift())),
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowRight | Named::ArrowDown),
                ..
            }) => Some(Msg::SwitcherCycle(false)),
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: Key::Named(Named::ArrowLeft | Named::ArrowUp),
                ..
            }) => Some(Msg::SwitcherCycle(true)),
            iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter),
                ..
            }) => Some(Msg::SwitcherConfirm),
            iced::Event::Keyboard(iced::keyboard::Event::ModifiersChanged(mods))
                if !mods.logo() && !mods.alt() =>
            {
                Some(Msg::SwitcherConfirm)
            }
            _ => None,
        });

        let peek_config_subscription = cosmic_config::config_subscription::<_, PeekSwitcherConfig>(
            "peek-config-sub",
            APP_ID.into(),
            CONFIG_VERSION,
        )
        .map(|update| Msg::SwitcherConfig(update.config));

        let mut subscriptions = vec![events, peek_config_subscription];
        if let Some(conn) = self.conn.clone() {
            subscriptions.push(backend::subscription(conn).map(Msg::Wayland));
        }
        iced::Subscription::batch(subscriptions)
    }

    fn view(&self) -> cosmic::Element<'_, Self::Message> {
        unreachable!()
    }

    fn view_window(&self, id: iced::window::Id) -> cosmic::Element<'_, Self::Message> {
        if let Some(surface) = self.layer_surfaces.get(&id) {
            return view::switcher_surface(self, surface.geometry);
        }
        cosmic::widget::Space::new().into()
    }

    fn on_close_requested(&self, _id: SurfaceId) -> Option<Msg> {
        None
    }

    fn core(&self) -> &cosmic::app::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::app::Core {
        &mut self.core
    }
}

fn try_fast_activate(args: &Args) -> bool {
    if matches!(
        std::env::var("COSMIC_SINGLE_INSTANCE").as_deref(),
        Ok("0" | "false" | "FALSE")
    ) {
        return false;
    }
    zbus::block_on(async {
        let Ok(conn) = zbus::Connection::session().await else {
            return false;
        };
        let path = "/dev/cosmicext/PeekSwitcher";
        let platform_data: HashMap<&str, zbus::Variant<'_>> = HashMap::new();
        let res = if args.reverse {
            conn.call_method(
                Some(APP_ID),
                path,
                Some("org.freedesktop.DbusActivation"),
                "ActivateAction",
                &("prev", Vec::<&str>::new(), platform_data),
            )
            .await
        } else {
            conn.call_method(
                Some(APP_ID),
                path,
                Some("org.freedesktop.DbusActivation"),
                "Activate",
                &(platform_data,),
            )
            .await
        };
        res.is_ok()
    })
}

pub fn main() -> iced::Result {
    let args = Args::parse();
    if try_fast_activate(&args) {
        return Ok(());
    }

    env_logger::init();
    cosmic::app::run_single_instance::<App>(
        cosmic::app::Settings::default()
            .no_main_window(true)
            .exit_on_close(false),
        args,
    )
}
