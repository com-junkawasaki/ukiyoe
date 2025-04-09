#![allow(unused)]

use gftd_pal::*;
use mockall::predicate::*;
use mockall::*;

// InputStateの変更をリッスンするモックオブジェクト
mock! {
    pub InputObserver {
        fn on_key_changed(&self, key: KeyCode, pressed: bool);
        fn on_mouse_button_changed(&self, button: MouseButton, pressed: bool);
        fn on_cursor_position_changed(&self, x: f32, y: f32);
        fn on_touch_changed(&self, touch: TouchInput);
        fn on_modifiers_changed(&self, modifiers: Modifiers);
    }
}

// モックを使った入力状態の監視と検証をカプセル化する構造体
pub struct MockInputTester {
    pub mock: MockInputObserver,
    pub input_state: InputState,
}

impl MockInputTester {
    pub fn new() -> Self {
        Self {
            mock: MockInputObserver::new(),
            input_state: InputState::default(),
        }
    }
    
    // 入力状態の変更をモックに通知するヘルパーメソッド
    pub fn update_key(&mut self, key: KeyCode, pressed: bool) {
        self.input_state.update_key(key, pressed);
        self.mock.on_key_changed(key, pressed);
    }
    
    pub fn update_mouse_button(&mut self, button: MouseButton, pressed: bool) {
        self.input_state.update_mouse_button(button, pressed);
        self.mock.on_mouse_button_changed(button, pressed);
    }
    
    pub fn update_cursor_position(&mut self, x: f32, y: f32) {
        self.input_state.update_cursor_position(x, y);
        self.mock.on_cursor_position_changed(x, y);
    }
    
    pub fn update_touch(&mut self, touch: TouchInput) {
        self.input_state.update_touch(touch);
        self.mock.on_touch_changed(touch);
    }
    
    pub fn update_modifiers(&mut self, modifiers: Modifiers) {
        self.input_state.update_modifiers(modifiers);
        self.mock.on_modifiers_changed(modifiers);
    }
}

// モックイベントループ
mock! {
    pub EventLoopMock {
        fn run_once<F>(&mut self, event_handler: F) 
        where
            F: FnMut(Event);
        
        fn exit(&mut self);
    }
} 