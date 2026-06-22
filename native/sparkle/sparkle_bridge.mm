#define NAPI_VERSION 8

#include <node_api.h>

#include <string>

#import <AppKit/AppKit.h>
#import <Foundation/Foundation.h>
#import <objc/message.h>

static id gUpdaterController = nil;
static id gUpdaterDelegate = nil;
static napi_threadsafe_function gStatusCallback = nullptr;
static const NSInteger SparkleUserUpdateChoiceInstall = 1;
static NSString *const YoRHaAllowsSparkleSkipThisVersionKey = @"YCAllowsSparkleSkipThisVersion";
static NSString *const YoRHaAllowsSparkleRemindMeLaterKey = @"YCAllowsSparkleRemindMeLater";

struct SparkleStatusEvent {
  std::string status;
  std::string version;
  std::string notes;
  std::string message;
  bool hasUpdateInfo = false;
  bool hasNotes = false;
};

static std::string ToStdString(NSString *value) {
  return value.UTF8String == nullptr ? std::string() : std::string(value.UTF8String);
}

static void SetObjectStringProperty(napi_env env, napi_value object, const char *propertyName, const std::string &value) {
  napi_value propertyValue;
  napi_create_string_utf8(env, value.c_str(), NAPI_AUTO_LENGTH, &propertyValue);
  napi_set_named_property(env, object, propertyName, propertyValue);
}

static void CallStatusCallback(napi_env env, napi_value jsCallback, void *context, void *data) {
  (void)context;

  SparkleStatusEvent *event = static_cast<SparkleStatusEvent *>(data);

  if (env != nullptr && jsCallback != nullptr) {
    napi_value argv[2];
    size_t argc = 1;

    napi_create_string_utf8(env, event->status.c_str(), NAPI_AUTO_LENGTH, &argv[0]);

    if (event->hasUpdateInfo) {
      napi_value updateInfo;
      napi_create_object(env, &updateInfo);
      SetObjectStringProperty(env, updateInfo, "version", event->version);

      if (event->hasNotes) {
        SetObjectStringProperty(env, updateInfo, "notes", event->notes);
      }

      argv[1] = updateInfo;
      argc = 2;
    } else if (!event->message.empty()) {
      napi_create_string_utf8(env, event->message.c_str(), NAPI_AUTO_LENGTH, &argv[1]);
      argc = 2;
    }

    napi_value thisArg;
    napi_get_undefined(env, &thisArg);
    napi_call_function(env, thisArg, jsCallback, argc, argv, nullptr);
  }

  delete event;
}

static bool SetStatusCallback(napi_env env, napi_value callback) {
  if (gStatusCallback != nullptr) {
    napi_release_threadsafe_function(gStatusCallback, napi_tsfn_abort);
    gStatusCallback = nullptr;
  }

  napi_value resourceName;
  napi_create_string_utf8(env, "SparkleStatusCallback", NAPI_AUTO_LENGTH, &resourceName);

  return napi_create_threadsafe_function(
    env,
    callback,
    nullptr,
    resourceName,
    0,
    1,
    nullptr,
    nullptr,
    nullptr,
    CallStatusCallback,
    &gStatusCallback
  ) == napi_ok;
}

static void QueueStatusEvent(SparkleStatusEvent *event) {
  if (gStatusCallback == nullptr) {
    delete event;
    return;
  }

  napi_status status = napi_call_threadsafe_function(gStatusCallback, event, napi_tsfn_nonblocking);

  if (status != napi_ok) {
    delete event;
  }
}

static NSString *GetObjectStringProperty(id object, NSString *propertyName) {
  SEL selector = NSSelectorFromString(propertyName);

  if (object == nil || ![object respondsToSelector:selector]) {
    return nil;
  }

  id value = ((id (*)(id, SEL))objc_msgSend)(object, selector);

  if ([value isKindOfClass:[NSString class]]) {
    return value;
  }

  return nil;
}

static NSDictionary *GetObjectDictionaryProperty(id object, NSString *propertyName) {
  SEL selector = NSSelectorFromString(propertyName);

  if (object == nil || ![object respondsToSelector:selector]) {
    return nil;
  }

  id value = ((id (*)(id, SEL))objc_msgSend)(object, selector);

  if ([value isKindOfClass:[NSDictionary class]]) {
    return value;
  }

  return nil;
}

static BOOL GetObjectBoolProperty(id object, NSString *propertyName, BOOL fallback) {
  SEL selector = NSSelectorFromString(propertyName);

  if (object == nil || ![object respondsToSelector:selector]) {
    return fallback;
  }

  return ((BOOL (*)(id, SEL))objc_msgSend)(object, selector);
}

static BOOL ParseBooleanValue(id value, BOOL *result) {
  if ([value isKindOfClass:[NSNumber class]]) {
    *result = [value boolValue];
    return YES;
  }

  if ([value isKindOfClass:[NSDictionary class]]) {
    *result = YES;
    return YES;
  }

  if (![value isKindOfClass:[NSString class]]) {
    return NO;
  }

  NSString *normalized = [[(NSString *)value stringByTrimmingCharactersInSet:[NSCharacterSet whitespaceAndNewlineCharacterSet]] lowercaseString];

  if (
    [normalized isEqualToString:@"1"] ||
    [normalized isEqualToString:@"true"] ||
    [normalized isEqualToString:@"yes"] ||
    [normalized isEqualToString:@"on"] ||
    [normalized isEqualToString:@"show"] ||
    [normalized isEqualToString:@"visible"]
  ) {
    *result = YES;
    return YES;
  }

  if (
    [normalized isEqualToString:@"0"] ||
    [normalized isEqualToString:@"false"] ||
    [normalized isEqualToString:@"no"] ||
    [normalized isEqualToString:@"off"] ||
    [normalized isEqualToString:@"hide"] ||
    [normalized isEqualToString:@"hidden"]
  ) {
    *result = NO;
    return YES;
  }

  return NO;
}

static BOOL ReadBooleanFromDictionary(NSDictionary *dictionary, NSArray<NSString *> *keys, BOOL *result) {
  for (NSString *key in keys) {
    id value = dictionary[key];

    if (value != nil && ParseBooleanValue(value, result)) {
      return YES;
    }
  }

  return NO;
}

static bool ReadBundleBoolean(NSString *key, bool fallback) {
  id value = [[NSBundle mainBundle] objectForInfoDictionaryKey:key];
  BOOL result = fallback ? YES : NO;

  if (ParseBooleanValue(value, &result)) {
    return result == YES;
  }

  return fallback;
}

static void SetButtonHiddenInView(NSView *view, NSString *identifier, BOOL hidden) {
  if ([view isKindOfClass:[NSButton class]] && [[view accessibilityIdentifier] isEqualToString:identifier]) {
    [view setHidden:hidden];
    return;
  }

  for (NSView *subview in [view subviews]) {
    SetButtonHiddenInView(subview, identifier, hidden);
  }
}

static id GetSparkleUserDriver() {
  SEL userDriverSelector = NSSelectorFromString(@"userDriver");

  if (gUpdaterController == nil || ![gUpdaterController respondsToSelector:userDriverSelector]) {
    return nil;
  }

  return ((id (*)(id, SEL))objc_msgSend)(gUpdaterController, userDriverSelector);
}

static NSWindow *GetActiveUpdateAlertWindow() {
  id userDriver = GetSparkleUserDriver();
  SEL activeAlertSelector = NSSelectorFromString(@"activeUpdateAlert");

  if (userDriver == nil || ![userDriver respondsToSelector:activeAlertSelector]) {
    return nil;
  }

  id activeAlert = ((id (*)(id, SEL))objc_msgSend)(userDriver, activeAlertSelector);
  SEL windowSelector = NSSelectorFromString(@"window");

  if (activeAlert == nil || ![activeAlert respondsToSelector:windowSelector]) {
    return nil;
  }

  id window = ((id (*)(id, SEL))objc_msgSend)(activeAlert, windowSelector);

  if ([window isKindOfClass:[NSWindow class]]) {
    return window;
  }

  return nil;
}

static void EmitSparkleStatus(NSString *status, NSString *message = nil) {
  SparkleStatusEvent *event = new SparkleStatusEvent();
  event->status = ToStdString(status);

  if (message != nil) {
    event->message = ToStdString(message);
  }

  QueueStatusEvent(event);
}

static void EmitSparkleUpdateAvailable(id item) {
  SparkleStatusEvent *event = new SparkleStatusEvent();
  event->status = "available";
  event->hasUpdateInfo = true;

  NSString *version = GetObjectStringProperty(item, @"displayVersionString");

  if (version.length == 0) {
    version = GetObjectStringProperty(item, @"versionString");
  }

  event->version = ToStdString(version.length == 0 ? @"Update" : version);

  NSString *notes = GetObjectStringProperty(item, @"itemDescription");

  if (notes.length == 0) {
    notes = GetObjectStringProperty(item, @"title");
  }

  if (notes.length > 0) {
    event->notes = ToStdString(notes);
    event->hasNotes = true;
  }

  QueueStatusEvent(event);
}

@interface YoRHaSparkleUpdaterDelegate : NSObject
@end

@implementation YoRHaSparkleUpdaterDelegate

- (void)updater:(id)updater didFindValidUpdate:(id)item {
  (void)updater;
  EmitSparkleUpdateAvailable(item);
}

- (void)updaterDidNotFindUpdate:(id)updater {
  (void)updater;
  EmitSparkleStatus(@"not-available");
}

- (void)updater:(id)updater didNotFindUpdateWithError:(NSError *)error {
  (void)updater;
  (void)error;
  EmitSparkleStatus(@"not-available");
}

- (void)updater:(id)updater didAbortWithError:(NSError *)error {
  (void)updater;

  NSString *message = error.localizedDescription ?: @"Sparkle update check failed";

  if ([message containsString:@"You're up to date"] ||
      [message containsString:@"up to date"]) {
    EmitSparkleStatus(@"not-available");
    return;
  }

  EmitSparkleStatus(@"error", message);
}

- (void)updater:(id)updater userDidMakeChoice:(NSInteger)choice forUpdate:(id)updateItem state:(id)state {
  (void)updater;
  (void)updateItem;
  (void)state;

  if (choice != SparkleUserUpdateChoiceInstall) {
    EmitSparkleStatus(@"exit");
  }
}

@end

static void ThrowError(napi_env env, NSString *message) {
  napi_throw_error(env, nullptr, message.UTF8String);
}

static NSString *GetStringProperty(napi_env env, napi_value object, const char *propertyName) {
  bool hasProperty = false;

  if (napi_has_named_property(env, object, propertyName, &hasProperty) != napi_ok || !hasProperty) {
    return nil;
  }

  napi_value propertyValue;

  if (napi_get_named_property(env, object, propertyName, &propertyValue) != napi_ok) {
    return nil;
  }

  napi_valuetype valueType;

  if (napi_typeof(env, propertyValue, &valueType) != napi_ok || valueType != napi_string) {
    return nil;
  }

  size_t length = 0;

  if (napi_get_value_string_utf8(env, propertyValue, nullptr, 0, &length) != napi_ok) {
    return nil;
  }

  char *buffer = static_cast<char *>(malloc(length + 1));

  if (buffer == nullptr) {
    return nil;
  }

  size_t copiedLength = 0;
  napi_status status = napi_get_value_string_utf8(env, propertyValue, buffer, length + 1, &copiedLength);

  if (status != napi_ok) {
    free(buffer);
    return nil;
  }

  NSString *result = [[NSString alloc] initWithBytes:buffer length:copiedLength encoding:NSUTF8StringEncoding];
  free(buffer);

  return result;
}

static bool GetFunctionProperty(napi_env env, napi_value object, const char *propertyName, napi_value *result) {
  bool hasProperty = false;

  if (napi_has_named_property(env, object, propertyName, &hasProperty) != napi_ok || !hasProperty) {
    return false;
  }

  napi_value propertyValue;

  if (napi_get_named_property(env, object, propertyName, &propertyValue) != napi_ok) {
    return false;
  }

  napi_valuetype valueType;

  if (napi_typeof(env, propertyValue, &valueType) != napi_ok || valueType != napi_function) {
    return false;
  }

  *result = propertyValue;

  return true;
}

static BOOL LoadSparkleFramework(NSString *frameworkPath, NSError **error) {
  if (NSClassFromString(@"SPUStandardUpdaterController") != Nil) {
    return YES;
  }

  NSString *resolvedFrameworkPath = frameworkPath;

  if (resolvedFrameworkPath.length == 0) {
    resolvedFrameworkPath = [[[NSBundle mainBundle] privateFrameworksPath] stringByAppendingPathComponent:@"Sparkle.framework"];
  }

  NSBundle *frameworkBundle = [NSBundle bundleWithPath:resolvedFrameworkPath];

  if (frameworkBundle == nil) {
    if (error != nullptr) {
      *error = [NSError errorWithDomain:@"YoRHaSparkleBridge"
                                   code:1
                               userInfo:@{
                                 NSLocalizedDescriptionKey: [NSString stringWithFormat:@"Sparkle.framework was not found at %@", resolvedFrameworkPath]
                               }];
    }

    return NO;
  }

  return [frameworkBundle loadAndReturnError:error];
}

static void CreateUpdaterController(NSString *frameworkPath, NSString **failureMessage) {
  @autoreleasepool {
    NSError *loadError = nil;

    if (!LoadSparkleFramework(frameworkPath, &loadError)) {
      *failureMessage = loadError.localizedDescription ?: @"Sparkle.framework could not be loaded";
      return;
    }

    if (gUpdaterController != nil) {
      return;
    }

    Class controllerClass = NSClassFromString(@"SPUStandardUpdaterController");

    if (controllerClass == Nil) {
      *failureMessage = @"SPUStandardUpdaterController is unavailable after loading Sparkle.framework";
      return;
    }

    if (gUpdaterDelegate == nil) {
      gUpdaterDelegate = [[YoRHaSparkleUpdaterDelegate alloc] init];
    }

    SEL initSelector = NSSelectorFromString(@"initWithStartingUpdater:updaterDelegate:userDriverDelegate:");
    id allocatedController = ((id (*)(id, SEL))objc_msgSend)(controllerClass, @selector(alloc));
    gUpdaterController = ((id (*)(id, SEL, BOOL, id, id))objc_msgSend)(
      allocatedController,
      initSelector,
      YES,
      gUpdaterDelegate,
      gUpdaterDelegate
    );

    if (gUpdaterController == nil) {
      *failureMessage = @"Sparkle updater controller could not be created";
    }
  }
}

static napi_value Start(napi_env env, napi_callback_info info) {
  size_t argc = 1;
  napi_value args[1];

  if (napi_get_cb_info(env, info, &argc, args, nullptr, nullptr) != napi_ok) {
    ThrowError(env, @"Could not read Sparkle start arguments");
    return nullptr;
  }

  NSString *frameworkPath = nil;
  napi_value statusCallback;

  if (argc >= 1) {
    napi_valuetype optionsType;

    if (napi_typeof(env, args[0], &optionsType) == napi_ok && optionsType == napi_object) {
      frameworkPath = GetStringProperty(env, args[0], "frameworkPath");

      if (GetFunctionProperty(env, args[0], "onStatus", &statusCallback) && !SetStatusCallback(env, statusCallback)) {
        ThrowError(env, @"Could not register Sparkle status callback");
        return nullptr;
      }
    }
  }

  __block NSString *failureMessage = nil;

  if ([NSThread isMainThread]) {
    CreateUpdaterController(frameworkPath, &failureMessage);
  } else {
    dispatch_sync(dispatch_get_main_queue(), ^{
      CreateUpdaterController(frameworkPath, &failureMessage);
    });
  }

  if (failureMessage != nil) {
    ThrowError(env, failureMessage);
    return nullptr;
  }

  napi_value result;
  napi_get_boolean(env, true, &result);

  return result;
}

static void RunCheckForUpdates(NSString **failureMessage) {
  @autoreleasepool {
    if (gUpdaterController == nil) {
      *failureMessage = @"Sparkle updater has not been started";
      return;
    }

    SEL checkSelector = NSSelectorFromString(@"checkForUpdates:");

    if (![gUpdaterController respondsToSelector:checkSelector]) {
      *failureMessage = @"Sparkle updater controller cannot check for updates";
      return;
    }

    ((void (*)(id, SEL, id))objc_msgSend)(gUpdaterController, checkSelector, nil);
  }
}

static void RunCheckForUpdatesInBackground(NSString **failureMessage) {
  @autoreleasepool {
    if (gUpdaterController == nil) {
      *failureMessage = @"Sparkle updater has not been started";
      return;
    }

    SEL updaterSelector = NSSelectorFromString(@"updater");

    if (![gUpdaterController respondsToSelector:updaterSelector]) {
      *failureMessage = @"Sparkle updater controller cannot access its updater";
      return;
    }

    id updater = ((id (*)(id, SEL))objc_msgSend)(gUpdaterController, updaterSelector);

    if (updater == nil) {
      *failureMessage = @"Sparkle updater is unavailable";
      return;
    }

    SEL checkSelector = NSSelectorFromString(@"checkForUpdatesInBackground");

    if (![updater respondsToSelector:checkSelector]) {
      *failureMessage = @"Sparkle updater cannot check for updates in the background";
      return;
    }

    ((void (*)(id, SEL))objc_msgSend)(updater, checkSelector);
  }
}

static napi_value CheckForUpdates(napi_env env, napi_callback_info info) {
  __block NSString *failureMessage = nil;

  if ([NSThread isMainThread]) {
    RunCheckForUpdates(&failureMessage);
  } else {
    dispatch_sync(dispatch_get_main_queue(), ^{
      RunCheckForUpdates(&failureMessage);
    });
  }

  if (failureMessage != nil) {
    ThrowError(env, failureMessage);
    return nullptr;
  }

  napi_value result;
  napi_get_undefined(env, &result);

  return result;
}

static napi_value CheckForUpdatesInBackground(napi_env env, napi_callback_info info) {
  __block NSString *failureMessage = nil;

  if ([NSThread isMainThread]) {
    RunCheckForUpdatesInBackground(&failureMessage);
  } else {
    dispatch_sync(dispatch_get_main_queue(), ^{
      RunCheckForUpdatesInBackground(&failureMessage);
    });
  }

  if (failureMessage != nil) {
    ThrowError(env, failureMessage);
    return nullptr;
  }

  napi_value result;
  napi_get_undefined(env, &result);

  return result;
}

static napi_value Init(napi_env env, napi_value exports) {
  napi_value start;
  napi_value checkForUpdates;
  napi_value checkForUpdatesInBackground;

  napi_create_function(env, "start", NAPI_AUTO_LENGTH, Start, nullptr, &start);
  napi_create_function(env, "checkForUpdates", NAPI_AUTO_LENGTH, CheckForUpdates, nullptr, &checkForUpdates);
  napi_create_function(env, "checkForUpdatesInBackground", NAPI_AUTO_LENGTH, CheckForUpdatesInBackground, nullptr, &checkForUpdatesInBackground);

  napi_set_named_property(env, exports, "start", start);
  napi_set_named_property(env, exports, "checkForUpdates", checkForUpdates);
  napi_set_named_property(env, exports, "checkForUpdatesInBackground", checkForUpdatesInBackground);

  return exports;
}

NAPI_MODULE(NODE_GYP_MODULE_NAME, Init)
