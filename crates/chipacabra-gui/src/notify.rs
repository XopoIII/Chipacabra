//! Native desktop notifications attributed to the Chipacabra app bundle.
//!
//! On macOS, calling `osascript display notification` attributes banners to
//! Script Editor and shows its scroll icon. Using `UNUserNotificationCenter`
//! from inside `Chipacabra.app` delivers banners with Chipacabra's own icon.

/// Whether the current executable is running inside a macOS `.app` bundle.
#[cfg(target_os = "macos")]
pub(crate) fn is_bundled_app() -> bool {
    objc2_foundation::NSBundle::mainBundle()
        .bundleIdentifier()
        .is_some()
}

/// Non-macOS builds do not distinguish bundled apps for notifications.
#[cfg(not(target_os = "macos"))]
pub(crate) fn is_bundled_app() -> bool {
    false
}

/// Registers a foreground presentation delegate and pre-authorizes notifications
/// on macOS so banners show with Chipacabra's own icon even while active.
#[cfg(target_os = "macos")]
pub(crate) fn install_delegate() {
    if !is_bundled_app() {
        return;
    }
    macos::install_delegate();
    macos::request_authorization_async();
}

/// No-op on non-macOS platforms.
#[cfg(not(target_os = "macos"))]
pub(crate) fn install_delegate() {}

/// Sends a native notification, preferring `UNUserNotificationCenter` when
/// running inside a macOS `.app` bundle and falling back to core automation.
pub(crate) fn send(title: &str, body: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    if is_bundled_app() {
        return macos::send_user_notification(title, body);
    }
    chipacabra_core::automation::notify(title, body)
}

/// Sends a notification only through the bundled macOS `UNUserNotificationCenter`
/// API (used by `--notify` helper invocations so they never recurse).
pub(crate) fn send_bundled_only(title: &str, body: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        if !is_bundled_app() {
            return Err("not running inside a macOS application bundle".to_owned());
        }
        macos::init_headless_app();
        macos::send_user_notification(title, body)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (title, body);
        Err("bundled macOS notification helper is only supported on macOS".to_owned())
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::sync::{OnceLock, mpsc};
    use std::time::Duration;

    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{Bool, ProtocolObject};
    use objc2_foundation::{NSError, NSString, NSUUID};
    use objc2_user_notifications::{
        UNAuthorizationOptions, UNMutableNotificationContent, UNNotificationRequest,
        UNNotificationSound, UNUserNotificationCenter,
    };

    /// Timeout waiting for `UNUserNotificationCenter` completion handlers.
    const NOTIFY_TIMEOUT: Duration = Duration::from_secs(5);

    #[expect(
        unsafe_code,
        reason = "define_class! implements Objective-C UNUserNotificationCenterDelegate"
    )]
    mod delegate {
        use objc2::rc::Retained;
        use objc2::runtime::{NSObject, NSObjectProtocol};
        use objc2::{AllocAnyThread, define_class};
        use objc2_user_notifications::{
            UNNotification, UNNotificationPresentationOptions, UNUserNotificationCenter,
            UNUserNotificationCenterDelegate,
        };

        define_class!(
            #[unsafe(super(NSObject))]
            #[name = "ChipacabraNotificationDelegate"]
            pub(super) struct NotificationDelegate;

            unsafe impl NSObjectProtocol for NotificationDelegate {}

            unsafe impl UNUserNotificationCenterDelegate for NotificationDelegate {
                #[unsafe(method(userNotificationCenter:willPresentNotification:withCompletionHandler:))]
                fn will_present(
                    &self,
                    _center: &UNUserNotificationCenter,
                    _notification: &UNNotification,
                    completion_handler: &block2::DynBlock<
                        dyn Fn(UNNotificationPresentationOptions),
                    >,
                ) {
                    let options = UNNotificationPresentationOptions::Banner
                        | UNNotificationPresentationOptions::List
                        | UNNotificationPresentationOptions::Sound;
                    completion_handler.call((options,));
                }
            }
        );

        impl NotificationDelegate {
            pub(super) fn new() -> Retained<Self> {
                let this = Self::alloc().set_ivars(());
                unsafe { objc2::msg_send![super(this), init] }
            }
        }
    }

    use delegate::NotificationDelegate;

    /// Keeps the Objective-C delegate alive because `UNUserNotificationCenter.delegate` is weak.
    struct RetainedDelegate(Retained<NotificationDelegate>);

    #[expect(
        unsafe_code,
        reason = "NotificationDelegate has no mutable state and is only invoked by macOS Notification Center"
    )]
    unsafe impl Send for RetainedDelegate {}
    #[expect(
        unsafe_code,
        reason = "NotificationDelegate has no mutable state and is only invoked by macOS Notification Center"
    )]
    unsafe impl Sync for RetainedDelegate {}

    static DELEGATE: OnceLock<RetainedDelegate> = OnceLock::new();

    /// Attaches the foreground presentation delegate once per process.
    pub(super) fn install_delegate() {
        let holder = DELEGATE.get_or_init(|| RetainedDelegate(NotificationDelegate::new()));
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let proto = ProtocolObject::from_ref(&*holder.0);
        center.setDelegate(Some(proto));
    }

    /// Initializes `NSApplication` in prohibited (no Dock icon) mode for `--notify`
    /// helper invocations so `usernoted` accepts the bundle connection.
    pub(super) fn init_headless_app() {
        if let Some(mtm) = objc2::MainThreadMarker::new() {
            let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
            let _ =
                app.setActivationPolicy(objc2_app_kit::NSApplicationActivationPolicy::Prohibited);
        }
    }

    /// Requests notification authorization without blocking startup.
    pub(super) fn request_authorization_async() {
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let block = RcBlock::new(|_granted: Bool, _error: *mut NSError| {});
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &block,
        );
    }

    /// Requests authorization when needed and posts a notification via `UNUserNotificationCenter`.
    pub(super) fn send_user_notification(title: &str, body: &str) -> Result<(), String> {
        install_delegate();
        let center = UNUserNotificationCenter::currentNotificationCenter();
        let (auth_tx, auth_rx) = mpsc::channel::<Result<bool, String>>();
        let auth_block = RcBlock::new(move |granted: Bool, error: *mut NSError| {
            let outcome = if error.is_null() {
                Ok(granted.as_bool())
            } else {
                #[expect(
                    unsafe_code,
                    reason = "error pointer is non-null and valid for the duration of the completion handler"
                )]
                let detail = unsafe { (&*error).localizedDescription().to_string() };
                Err(detail)
            };
            let _ = auth_tx.send(outcome);
        });
        center.requestAuthorizationWithOptions_completionHandler(
            UNAuthorizationOptions::Alert | UNAuthorizationOptions::Sound,
            &auth_block,
        );
        match auth_rx.recv_timeout(NOTIFY_TIMEOUT) {
            Ok(Ok(true)) => {}
            Ok(Ok(false)) => {
                return Err("notification permission was not granted".to_owned());
            }
            Ok(Err(error)) => return Err(error),
            Err(_) => return Err("timed out requesting notification permission".to_owned()),
        }

        let content = UNMutableNotificationContent::new();
        content.setTitle(&NSString::from_str(title));
        content.setBody(&NSString::from_str(body));
        content.setSound(Some(&UNNotificationSound::defaultSound()));

        let id = NSUUID::UUID().UUIDString();
        let request =
            UNNotificationRequest::requestWithIdentifier_content_trigger(&id, &content, None);
        let (send_tx, send_rx) = mpsc::channel::<Result<(), String>>();
        let send_block = RcBlock::new(move |error: *mut NSError| {
            let outcome = if error.is_null() {
                Ok(())
            } else {
                #[expect(
                    unsafe_code,
                    reason = "error pointer is non-null and valid for the duration of the completion handler"
                )]
                let detail = unsafe { (&*error).localizedDescription().to_string() };
                Err(detail)
            };
            let _ = send_tx.send(outcome);
        });
        center.addNotificationRequest_withCompletionHandler(&request, Some(&send_block));
        match send_rx.recv_timeout(NOTIFY_TIMEOUT) {
            Ok(result) => result,
            Err(_) => Err("timed out posting notification".to_owned()),
        }
    }
}
