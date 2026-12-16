use super::subscription::{TokenRequest, TokenUpdate};
use cctk::sctk::activation::{RequestData, RequestDataExt};
use cctk::sctk::reexports::calloop;
use cctk::sctk::reexports::calloop_wayland_source::WaylandSource;
use cctk::sctk::seat::{SeatHandler, SeatState};
use cctk::sctk::{self};
use cctk::wayland_client::protocol::wl_seat::WlSeat;
use cctk::wayland_client::protocol::wl_surface::WlSurface;
use cctk::wayland_client::{self};
use iced_futures::futures::channel::mpsc::UnboundedSender;
use sctk::activation::{ActivationHandler, ActivationState};
use sctk::registry::{ProvidesRegistryState, RegistryState};
use std::os::fd::{FromRawFd, RawFd};
use std::os::unix::net::UnixStream;
use std::sync::LazyLock;
use wayland_client::globals::registry_queue_init;
use wayland_client::{Connection, QueueHandle};

pub static SOCKET: LazyLock<Option<String>> = LazyLock::new(|| {
    let socket_res = std::env::var("X_PRIVILEGED_WAYLAND_SOCKET").ok();

    unsafe {
        std::env::remove_var("X_PRIVILEGED_WAYLAND_SOCKET");
    }

    socket_res
});

struct AppData {
    exit: bool,
    queue_handle: QueueHandle<Self>,
    registry_state: RegistryState,
    activation_state: Option<ActivationState>,
    tx: UnboundedSender<TokenUpdate>,
    seat_state: SeatState,
}

impl ProvidesRegistryState for AppData {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }

    sctk::registry_handlers!();
}

struct ExecRequestData {
    data: RequestData,
    exec: String,
}

impl RequestDataExt for ExecRequestData {
    fn app_id(&self) -> Option<&str> {
        self.data.app_id()
    }

    fn seat_and_serial(&self) -> Option<(&WlSeat, u32)> {
        self.data.seat_and_serial()
    }

    fn surface(&self) -> Option<&WlSurface> {
        self.data.surface()
    }
}

impl ActivationHandler for AppData {
    type RequestData = ExecRequestData;
    fn new_token(&mut self, token: String, data: &ExecRequestData) {
        let _ = self.tx.unbounded_send(TokenUpdate::ActivationToken {
            token: Some(token),
            exec: data.exec.clone(),
        });
    }
}

impl SeatHandler for AppData {
    fn seat_state(&mut self) -> &mut sctk::seat::SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}

    fn new_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: WlSeat,
        _: sctk::seat::Capability,
    ) {
    }

    fn remove_capability(
        &mut self,
        _: &Connection,
        _: &QueueHandle<Self>,
        _: WlSeat,
        _: sctk::seat::Capability,
    ) {
    }

    fn remove_seat(&mut self, _: &Connection, _: &QueueHandle<Self>, _: WlSeat) {}
}

fn exit_applet(why: &dyn std::fmt::Debug) -> ! {
    tracing::error!(
        ?why,
        "Cannot connect to the panel. The applet will now exit."
    );
    std::process::exit(1)
}

pub(crate) fn wayland_handler(
    tx: UnboundedSender<TokenUpdate>,
    rx: calloop::channel::Channel<TokenRequest>,
) {
    let socket = SOCKET.as_deref().and_then(|fd| {
        fd.parse::<RawFd>()
            .ok()
            .map(|fd| unsafe { UnixStream::from_raw_fd(fd) })
    });

    let conn = if let Some(socket) = socket {
        Connection::from_socket(socket)
    } else {
        Connection::connect_to_env()
    }
    .unwrap_or_else(|why| exit_applet(&why));
    let (globals, event_queue) = registry_queue_init(&conn).unwrap_or_else(|why| exit_applet(&why));

    let mut event_loop =
        calloop::EventLoop::<AppData>::try_new().unwrap_or_else(|why| exit_applet(&why));
    let qh = event_queue.handle();
    let wayland_source = WaylandSource::new(conn, event_queue);
    let handle = event_loop.handle();
    if let Err(why) = wayland_source.insert(handle.clone()) {
        exit_applet(&why.error);
    }

    if handle
        .insert_source(rx, |event, _, state| match event {
            calloop::channel::Event::Msg(TokenRequest { app_id, exec }) => {
                if let Some(activation_state) = state.activation_state.as_ref() {
                    activation_state.request_token_with_data(
                        &state.queue_handle,
                        ExecRequestData {
                            data: RequestData {
                                app_id: Some(app_id),
                                seat_and_serial: state
                                    .seat_state
                                    .seats()
                                    .next()
                                    .map(|seat| (seat, 0)),
                                surface: None,
                            },
                            exec,
                        },
                    );
                } else {
                    let _ = state
                        .tx
                        .unbounded_send(TokenUpdate::ActivationToken { token: None, exec });
                }
            }
            calloop::channel::Event::Closed => {
                state.exit = true;
            }
        })
        .is_err()
    {
        return;
    }
    let registry_state = RegistryState::new(&globals);
    let mut app_data = AppData {
        exit: false,
        tx,
        seat_state: SeatState::new(&globals, &qh),
        activation_state: ActivationState::bind::<AppData>(&globals, &qh).ok(),
        queue_handle: qh,
        registry_state,
    };

    loop {
        if app_data.exit {
            break;
        }

        if let Err(why) = event_loop.dispatch(None, &mut app_data) {
            if let calloop::Error::IoError(ref why) = why
                && why.kind() == std::io::ErrorKind::BrokenPipe
            {
                tracing::info!("Connection to panel has ended. The applet will now exit with it.");
                break;
            }

            tracing::error!(?why, "dispatch error on Wayland connection to panel");
            break;
        }
    }
}

sctk::delegate_activation!(AppData, ExecRequestData);
sctk::delegate_seat!(AppData);
sctk::delegate_registry!(AppData);
