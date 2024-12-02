// use multiinput::*;
// use tauri::{AppHandle, Manager};
// use tracing::info;

// #[derive(serde::Serialize)]
// struct ControllerAction {
//     button: String
// }

// pub fn init_pad_controller(app: AppHandle) {
//     tauri::async_runtime::spawn(async move {
//         info!("[Pad Controller] INIT");

//         let mut manager = RawInputManager::new().unwrap();

//         manager.register_devices(DeviceType::Joysticks(XInputInclude::True));

//         let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(20));

//         loop {

//             interval.tick().await;

//             if let Some(event) = manager.get_event() {
//                 match event {
//                     RawEvent::JoystickHatSwitchEvent(one, state) => {
//                         info!("CONTROLLER JoystickHatSwitchEvent {:?} - {:?}", one, state);

//                         if state == HatSwitch::Down {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "DOWN".to_owned() });
//                         }

//                         if state == HatSwitch::Up {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "UP".to_owned() });
//                         }

//                         if state == HatSwitch::Left {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "LEFT".to_owned() });
//                         }

//                         if state == HatSwitch::Right {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "RIGHT".to_owned() });
//                         }

                        
//                     }
//                     // RawEvent::JoystickAxisEvent(one, state, two) => {
//                     //     info!("CONTROLLER JoystickButtonEvent {:?} - {:?} - {:?}", one, state, two);
//                     // }
//                     RawEvent::JoystickButtonEvent(one, button_index, state) => {
//                         info!("CONTROLLER JoystickButtonEvent {:?} - button_index: {:?} - {:?}", one, button_index, state);

//                         if button_index == 0 && state == multiinput::State::Pressed {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "A".to_owned() });
//                         }

//                         if button_index == 1 && state == multiinput::State::Pressed {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "B".to_owned() });
//                         }

//                         if button_index == 2 && state == multiinput::State::Pressed {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "X".to_owned() });
//                         }

//                         if button_index == 3 && state == multiinput::State::Pressed {
//                             let _ = app.emit_to("overlay", "controller-action", &ControllerAction { button: "Y".to_owned() });
//                         }

//                     }
//                     _ => (),
//                 };
//             }
//         }
//     });
// }