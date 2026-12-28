//! Headless Sparkle 2 [`UpdateDriver`] for macOS.
//!
//! Uses `SPUUpdater` with a custom `SPUUserDriver` instead of `SPUStandardUpdaterController`
//! so Sparkle 2 handles appcast fetching, EdDSA verification, delta downloads, `/Applications`
//! installation, and relaunching under the hood without ever opening Sparkle's native window.
//! All UI is rendered by the app's own update modal via `gpui_updater::Updater`.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::path::{Path, PathBuf};
use std::ptr::NonNull;

use block2::{Block, RcBlock};
use gpui_updater_core::{
    AppcastVersion, Asset, DriverEvent, DriverEvents, ErrorKind, Release, UpdateDriver,
    UpdateError, Version,
};
use objc2::rc::{Allocated, Retained};
use objc2::runtime::{AnyClass, AnyObject, NSObject, NSObjectProtocol};
use objc2::{define_class, msg_send, DefinedClass, MainThreadMarker, MainThreadOnly};
use objc2_foundation::{NSBundle, NSError, NSInteger, NSString, NSURL};

/// `SPUUserUpdateChoiceInstall` from Sparkle's `SPUUserUpdateState.h`.
const SPU_USER_UPDATE_CHOICE_INSTALL: NSInteger = 1;
/// `SPUUserUpdateChoiceDismiss` from Sparkle's `SPUUserUpdateState.h`.
const SPU_USER_UPDATE_CHOICE_DISMISS: NSInteger = 2;

const SPU_UPDATER_CLASS: &std::ffi::CStr = c"SPUUpdater";
const SPU_PERMISSION_RESPONSE_CLASS: &std::ffi::CStr = c"SUUpdatePermissionResponse";

struct UserDriverIvars {
    events: DriverEvents,
    downloaded_bytes: Cell<u64>,
    expected_bytes: Cell<Option<u64>>,
    last_version: RefCell<Option<Version>>,
    pending_install_reply: RefCell<Option<RcBlock<dyn Fn(NSInteger)>>>,
    pending_relaunch_reply: RefCell<Option<RcBlock<dyn Fn(NSInteger)>>>,
    download_cancellation: RefCell<Option<RcBlock<dyn Fn()>>>,
}

define_class!(
    // SAFETY:
    // - NSObject has no subclassing requirements.
    // - `HeadlessSparkleUserDriver` does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[ivars = UserDriverIvars]
    struct HeadlessSparkleUserDriver;

    // SAFETY: NSObjectProtocol has no additional requirements.
    unsafe impl NSObjectProtocol for HeadlessSparkleUserDriver {}

    // Implements Sparkle 2's `SPUUserDriver` protocol methods so Sparkle never opens its own UI.
    impl HeadlessSparkleUserDriver {
        #[unsafe(method(showUpdatePermissionRequest:reply:))]
        fn show_update_permission_request(
            &self,
            _request: &AnyObject,
            reply: &Block<dyn Fn(NonNull<AnyObject>)>,
        ) {
            if let Some(cls) = AnyClass::get(SPU_PERMISSION_RESPONSE_CLASS) {
                // SAFETY: `SUUpdatePermissionResponse` designated initializer from Sparkle 2.
                let allocated: Allocated<AnyObject> = unsafe { msg_send![cls, alloc] };
                let response: Option<Retained<AnyObject>> = unsafe {
                    msg_send![
                        allocated,
                        initWithAutomaticUpdateChecks: true,
                        sendSystemProfile: false,
                    ]
                };
                if let Some(response) = response {
                    reply.call((NonNull::from(&*response),));
                }
            }
        }

        #[unsafe(method(showUserInitiatedUpdateCheckWithCancellation:))]
        fn show_user_initiated_update_check(&self, _cancellation: &Block<dyn Fn()>) {
            self.emit(DriverEvent::Checking);
        }

        #[unsafe(method(showUpdateFoundWithAppcastItem:state:reply:))]
        fn show_update_found(
            &self,
            item: &AnyObject,
            _state: &AnyObject,
            reply: &Block<dyn Fn(NSInteger)>,
        ) {
            match release_from_appcast_item(item) {
                Some(release) => {
                    *self.ivars().last_version.borrow_mut() = Some(release.version.clone());
                    *self.ivars().pending_install_reply.borrow_mut() = Some(reply.copy());
                    self.emit(DriverEvent::Found(release));
                }
                None => {
                    reply.call((SPU_USER_UPDATE_CHOICE_DISMISS,));
                    self.emit(DriverEvent::Settled);
                }
            }
        }

        #[unsafe(method(showUpdateReleaseNotesWithDownloadData:))]
        fn show_update_release_notes(&self, _download_data: &AnyObject) {}

        #[unsafe(method(showUpdateReleaseNotesFailedToDownloadWithError:))]
        fn show_update_release_notes_failed(&self, _error: &NSError) {}

        #[unsafe(method(showUpdateNotFoundWithError:acknowledgement:))]
        fn show_update_not_found(
            &self,
            _error: &NSError,
            acknowledgement: &Block<dyn Fn()>,
        ) {
            self.emit(DriverEvent::UpToDate);
            acknowledgement.call(());
        }

        #[unsafe(method(showUpdaterError:acknowledgement:))]
        fn show_updater_error(&self, error: &NSError, acknowledgement: &Block<dyn Fn()>) {
            let msg = error.localizedDescription().to_string();
            yc_backend::logging::log_backend("WARN", "updater", &format!("Sparkle error: {msg}"));
            self.emit(DriverEvent::Failed(UpdateError::new(ErrorKind::Other, msg)));
            acknowledgement.call(());
        }

        #[unsafe(method(showDownloadInitiatedWithCancellation:))]
        fn show_download_initiated(&self, cancellation: &Block<dyn Fn()>) {
            *self.ivars().download_cancellation.borrow_mut() = Some(cancellation.copy());
            self.ivars().downloaded_bytes.set(0);
            self.ivars().expected_bytes.set(None);
            self.emit(DriverEvent::Downloading {
                downloaded: 0,
                total: None,
            });
        }

        #[unsafe(method(showDownloadDidReceiveExpectedContentLength:))]
        fn show_download_expected_length(&self, expected_content_length: u64) {
            let total = (expected_content_length > 0).then_some(expected_content_length);
            self.ivars().expected_bytes.set(total);
            self.emit(DriverEvent::Downloading {
                downloaded: self.ivars().downloaded_bytes.get(),
                total,
            });
        }

        #[unsafe(method(showDownloadDidReceiveDataOfLength:))]
        fn show_download_data_length(&self, length: u64) {
            let downloaded = self.ivars().downloaded_bytes.get().saturating_add(length);
            self.ivars().downloaded_bytes.set(downloaded);
            self.emit(DriverEvent::Downloading {
                downloaded,
                total: self.ivars().expected_bytes.get(),
            });
        }

        #[unsafe(method(showDownloadDidStartExtractingUpdate))]
        fn show_download_started_extracting(&self) {
            *self.ivars().download_cancellation.borrow_mut() = None;
            self.emit(DriverEvent::Installing);
        }

        #[unsafe(method(showExtractionReceivedProgress:))]
        fn show_extraction_progress(&self, _progress: f64) {
            self.emit(DriverEvent::Installing);
        }

        #[unsafe(method(showReadyToInstallAndRelaunch:))]
        fn show_ready_to_install(&self, reply: &Block<dyn Fn(NSInteger)>) {
            *self.ivars().pending_relaunch_reply.borrow_mut() = Some(reply.copy());
            let version = self
                .ivars()
                .last_version
                .borrow()
                .clone()
                .unwrap_or_else(|| Version::new(0, 0, 0));
            self.emit(DriverEvent::ReadyToRelaunch(version));
        }

        #[unsafe(method(showInstallingUpdateWithApplicationTerminated:retryTerminatingApplication:))]
        fn show_installing_update(
            &self,
            _application_terminated: bool,
            _retry: &Block<dyn Fn()>,
        ) {
            self.emit(DriverEvent::Installing);
        }

        #[unsafe(method(showUpdateInstalledAndRelaunched:acknowledgement:))]
        fn show_update_installed(
            &self,
            _relaunched: bool,
            acknowledgement: &Block<dyn Fn()>,
        ) {
            self.emit(DriverEvent::Settled);
            acknowledgement.call(());
        }

        #[unsafe(method(dismissUpdateInstallation))]
        fn dismiss_update_installation(&self) {
            self.clear_pending();
            self.emit(DriverEvent::Settled);
        }

        #[unsafe(method(showUpdateInFocus))]
        fn show_update_in_focus(&self) {}
    }
);

impl HeadlessSparkleUserDriver {
    fn new(mtm: MainThreadMarker, events: DriverEvents) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(UserDriverIvars {
            events,
            downloaded_bytes: Cell::new(0),
            expected_bytes: Cell::new(None),
            last_version: RefCell::new(None),
            pending_install_reply: RefCell::new(None),
            pending_relaunch_reply: RefCell::new(None),
            download_cancellation: RefCell::new(None),
        });
        // SAFETY: `init` is NSObject's designated initializer.
        unsafe { msg_send![super(this), init] }
    }

    fn emit(&self, event: DriverEvent) {
        self.ivars().events.emit(event);
    }

    fn take_install_reply(&self) -> Option<RcBlock<dyn Fn(NSInteger)>> {
        self.ivars().pending_install_reply.borrow_mut().take()
    }

    fn take_relaunch_reply(&self) -> Option<RcBlock<dyn Fn(NSInteger)>> {
        self.ivars().pending_relaunch_reply.borrow_mut().take()
    }

    fn take_cancellation(&self) -> Option<RcBlock<dyn Fn()>> {
        self.ivars().download_cancellation.borrow_mut().take()
    }

    fn clear_pending(&self) {
        *self.ivars().pending_install_reply.borrow_mut() = None;
        *self.ivars().pending_relaunch_reply.borrow_mut() = None;
        *self.ivars().download_cancellation.borrow_mut() = None;
    }
}

struct Session {
    events: DriverEvents,
    updater: Retained<AnyObject>,
    user_driver: Retained<HeadlessSparkleUserDriver>,
}

pub struct HeadlessSparkleDriver {
    updater_class: &'static AnyClass,
    _framework: Retained<NSBundle>,
    events: Option<DriverEvents>,
    start_error: Option<String>,
    session: Option<Session>,
}

impl HeadlessSparkleDriver {
    pub fn load() -> Result<Option<Self>, String> {
        if MainThreadMarker::new().is_none() {
            return Err("Sparkle must be loaded on the main thread".into());
        }
        let main = NSBundle::mainBundle();
        let bundle_path = PathBuf::from(main.bundlePath().to_string());
        if bundle_path.extension().is_none_or(|e| e != "app") {
            return Ok(None);
        }
        let Some(frameworks_dir) = main.privateFrameworksPath() else {
            return Ok(None);
        };
        let framework_path = PathBuf::from(frameworks_dir.to_string()).join("Sparkle.framework");
        if !framework_path.exists() {
            return Ok(None);
        }
        if info_string(&main, "SUPublicEDKey").is_none() {
            return Err("Info.plist is missing SUPublicEDKey".into());
        }
        if info_string(&main, "SUFeedURL").is_none() {
            return Err("Info.plist is missing SUFeedURL".into());
        }

        let framework = load_framework(&framework_path)?;
        let updater_class = AnyClass::get(SPU_UPDATER_CLASS)
            .ok_or_else(|| "Sparkle.framework does not expose SPUUpdater (Sparkle 2 required)".to_string())?;

        Ok(Some(Self {
            updater_class,
            _framework: framework,
            events: None,
            start_error: None,
            session: None,
        }))
    }

    pub fn check_in_background(&self) {
        if let Some(session) = &self.session {
            // SAFETY: `canCheckForUpdates` is a BOOL property on SPUUpdater.
            let can_check: bool = unsafe { msg_send![&session.updater, canCheckForUpdates] };
            if !can_check {
                return;
            }
            // SAFETY: `-[SPUUpdater checkForUpdatesInBackground]` takes no arguments and returns void.
            let () = unsafe { msg_send![&session.updater, checkForUpdatesInBackground] };
        }
    }
}

impl UpdateDriver for HeadlessSparkleDriver {
    fn start(&mut self, events: DriverEvents) {
        if self.session.is_some() {
            return;
        }
        self.events = Some(events.clone());
        let Some(mtm) = MainThreadMarker::new() else {
            let msg = "Sparkle must be started on the main thread".to_string();
            self.start_error = Some(msg.clone());
            events.emit(DriverEvent::Failed(UpdateError::new(ErrorKind::Other, msg)));
            return;
        };

        let main = NSBundle::mainBundle();
        let user_driver = HeadlessSparkleUserDriver::new(mtm, events.clone());

        // SAFETY: `alloc` + `initWithHostBundle:applicationBundle:userDriver:delegate:` is
        // SPUUpdater's designated initializer in Sparkle 2.
        let allocated: Allocated<AnyObject> = unsafe { msg_send![self.updater_class, alloc] };
        let updater: Option<Retained<AnyObject>> = unsafe {
            msg_send![
                allocated,
                initWithHostBundle: &*main,
                applicationBundle: &*main,
                userDriver: &*user_driver,
                delegate: None::<&AnyObject>,
            ]
        };
        let Some(updater) = updater else {
            let msg = "Sparkle could not initialize SPUUpdater".to_string();
            yc_backend::logging::log_backend("WARN", "updater", &msg);
            self.start_error = Some(msg.clone());
            events.emit(DriverEvent::Failed(UpdateError::new(ErrorKind::Other, msg)));
            return;
        };

        // SAFETY: `-[SPUUpdater startUpdater:]` takes `NSError **` and returns BOOL.
        let started: Result<(), Retained<NSError>> =
            unsafe { msg_send![&updater, startUpdater: _] };
        if let Err(error) = started {
            let msg = format!("Sparkle failed to start: {}", error.localizedDescription());
            yc_backend::logging::log_backend("WARN", "updater", &msg);
            self.start_error = Some(msg.clone());
            events.emit(DriverEvent::Failed(UpdateError::new(ErrorKind::Other, msg)));
            return;
        }

        self.start_error = None;
        self.session = Some(Session {
            events,
            updater,
            user_driver,
        });
    }

    fn check(&mut self) {
        let Some(session) = &self.session else {
            if let Some(events) = &self.events {
                let msg = self
                    .start_error
                    .clone()
                    .unwrap_or_else(|| "Sparkle updater is not started".to_string());
                events.emit(DriverEvent::Failed(UpdateError::new(ErrorKind::Other, msg)));
            }
            return;
        };
        // SAFETY: `canCheckForUpdates` is a BOOL property on SPUUpdater.
        let can_check: bool = unsafe { msg_send![&session.updater, canCheckForUpdates] };
        if can_check {
            session.events.emit(DriverEvent::Checking);
        } else {
            yc_backend::logging::log_backend(
                "WARN",
                "updater",
                "SPUUpdater.canCheckForUpdates is false during manual update check",
            );
        }
        // SAFETY: `-[SPUUpdater checkForUpdates]` takes no arguments and returns void.
        let () = unsafe { msg_send![&session.updater, checkForUpdates] };
    }

    fn install(&mut self) {
        let Some(session) = &self.session else {
            return;
        };
        if let Some(reply) = session.user_driver.take_install_reply() {
            reply.call((SPU_USER_UPDATE_CHOICE_INSTALL,));
        }
    }

    fn relaunch(&mut self) {
        let Some(session) = &self.session else {
            return;
        };
        if let Some(reply) = session.user_driver.take_relaunch_reply() {
            reply.call((SPU_USER_UPDATE_CHOICE_INSTALL,));
        }
    }

    fn cancel(&mut self) {
        if let Some(session) = &self.session {
            if let Some(cancel) = session.user_driver.take_cancellation() {
                cancel.call(());
            }
        }
    }
}

impl fmt::Debug for HeadlessSparkleDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HeadlessSparkleDriver")
            .field("started", &self.session.is_some())
            .finish()
    }
}

fn release_from_appcast_item(item: &AnyObject) -> Option<Release> {
    // SAFETY: Read-only properties declared on Sparkle 2's `SUAppcastItem`.
    let display: Option<Retained<NSString>> = unsafe { msg_send![item, displayVersionString] };
    let bundle: Option<Retained<NSString>> = unsafe { msg_send![item, versionString] };
    let display = display.map(|s| s.to_string());
    let bundle = bundle.map(|s| s.to_string());
    let version = AppcastVersion::ShortVersionString
        .resolve(display.as_deref(), bundle.as_deref())
        .ok()?;

    let file_url: Option<Retained<NSURL>> = unsafe { msg_send![item, fileURL] };
    let info_url: Option<Retained<NSURL>> = unsafe { msg_send![item, infoURL] };
    let length: u64 = unsafe { msg_send![item, contentLength] };
    let description: Option<Retained<NSString>> = unsafe { msg_send![item, itemDescription] };
    let notes_url: Option<Retained<NSURL>> = unsafe { msg_send![item, releaseNotesURL] };

    let url = file_url
        .or(info_url)
        .and_then(|u| u.absoluteString().map(|s| s.to_string()))
        .unwrap_or_default();
    let name = url
        .split(['?', '#'])
        .next()
        .and_then(|path| path.rsplit('/').next())
        .filter(|name| !name.is_empty())
        .unwrap_or("update")
        .to_string();

    let mut release = Release::new(version, Asset::new(name, url, length));
    release.notes = description
        .map(|d| d.to_string())
        .filter(|d| !d.trim().is_empty())
        .or_else(|| notes_url.and_then(|u| u.absoluteString().map(|s| s.to_string())));
    Some(release)
}

fn info_string(bundle: &NSBundle, key: &str) -> Option<String> {
    let value = bundle.objectForInfoDictionaryKey(&NSString::from_str(key))?;
    let value = value.downcast::<NSString>().ok()?.to_string();
    (!value.trim().is_empty()).then_some(value)
}

fn load_framework(path: &Path) -> Result<Retained<NSBundle>, String> {
    let framework = NSBundle::bundleWithPath(&NSString::from_str(&path.to_string_lossy()))
        .ok_or_else(|| format!("{} is not a valid bundle", path.display()))?;
    // SAFETY: Loads the code-signed embedded Sparkle.framework at runtime.
    unsafe { framework.loadAndReturnError() }
        .map_err(|error| format!("failed to load Sparkle.framework: {}", error.localizedDescription()))?;
    Ok(framework)
}
