use anyhow::Result;
use gftd_backends::wgpu::WgpuBackend;
use gftd_core::app::{Application, WindowConfig};
use gftd_core::elm::{Cmd, Model, Msg, Sub, Update};
use gftd_core::renderer::Renderer;
use gftd_pal::event::{Event, Key, WindowEvent};
use gftd_ui::components::{Button, Container, Text, Checkbox, RadioButton};
use gftd_ui::dsl::{Element, Event as UiEvent};
use gftd_ui::layout::{Direction, Layout};
use gftd_ui::styling::Style;
use std::collections::HashMap;

// Input form model
#[derive(Clone, Debug)]
struct FormModel {
    name: String,
    email: String,
    gender: String,
    agree_terms: bool,
    subscribe_newsletter: bool,
    show_performance: bool,
}

// Input form messages
#[derive(Clone, Debug)]
enum FormMsg {
    NameChanged(String),
    EmailChanged(String),
    GenderChanged(String),
    AgreeTermsChanged(bool),
    SubscribeNewsletterChanged(bool),
    Submit,
    TogglePerformance,
    Noop,
}

impl Model for FormModel {
    type Msg = FormMsg;
    
    fn init() -> (Self, Cmd<Self::Msg>) {
        (
            Self {
                name: String::new(),
                email: String::new(),
                gender: String::new(),
                agree_terms: false,
                subscribe_newsletter: false,
                show_performance: false,
            },
            Cmd::none(),
        )
    }
}

impl Update for FormModel {
    fn update(&mut self, msg: Self::Msg) -> Cmd<Self::Msg> {
        match msg {
            FormMsg::NameChanged(name) => {
                self.name = name;
                Cmd::none()
            }
            FormMsg::EmailChanged(email) => {
                self.email = email;
                Cmd::none()
            }
            FormMsg::GenderChanged(gender) => {
                self.gender = gender;
                Cmd::none()
            }
            FormMsg::AgreeTermsChanged(checked) => {
                self.agree_terms = checked;
                Cmd::none()
            }
            FormMsg::SubscribeNewsletterChanged(checked) => {
                self.subscribe_newsletter = checked;
                Cmd::none()
            }
            FormMsg::Submit => {
                println!("Form submitted - Name: {}, Email: {}", self.name, self.email);
                println!("Gender: {}", self.gender);
                println!("Terms agreed: {}, Newsletter: {}", self.agree_terms, self.subscribe_newsletter);
                Cmd::none()
            }
            FormMsg::TogglePerformance => {
                self.show_performance = !self.show_performance;
                Cmd::none()
            }
            FormMsg::Noop => Cmd::none(),
        }
    }
    
    fn view(&self) -> Element {
        // Main container
        Container::new()
            .with_layout(Layout {
                direction: Direction::Vertical,
                padding: 20.0,
                ..Default::default()
            })
            .with_style(Style {
                background_color: Some([0.9, 0.9, 0.9, 1.0]),
                ..Default::default()
            })
            .with_child(
                // Title
                Text::new("Input Form Example")
                    .with_style(Style {
                        font_size: Some(24.0),
                        margin_bottom: Some(20.0),
                        ..Default::default()
                    })
            )
            .with_child(
                // Name field label
                Text::new("Name:")
                    .with_style(Style {
                        margin_bottom: Some(5.0),
                        ..Default::default()
                    })
            )
            .with_child(
                // Name text field
                Element::TextField {
                    attributes: vec![
                        gftd_ui::dsl::Attribute::String("placeholder".to_string(), "Enter your name".to_string()),
                        gftd_ui::dsl::Attribute::Number("width".to_string(), 300.0),
                        gftd_ui::dsl::Attribute::Number("height".to_string(), 30.0),
                        gftd_ui::dsl::Attribute::Style(Style {
                            margin_bottom: Some(15.0),
                            border_width: Some(1.0),
                            border_color: Some([0.7, 0.7, 0.7, 1.0]),
                            border_radius: Some(4.0),
                            padding: Some(8.0),
                            ..Default::default()
                        }),
                    ],
                    events: vec![create_change_event("name_changed", vec![])],
                    placeholder: "Enter your name".to_string(),
                    value: self.name.clone(),
                }
            )
            .with_child(
                // Email field label
                Text::new("Email:")
                    .with_style(Style {
                        margin_bottom: Some(5.0),
                        ..Default::default()
                    })
            )
            .with_child(
                // Email text field
                Element::TextField {
                    attributes: vec![
                        gftd_ui::dsl::Attribute::String("placeholder".to_string(), "Enter your email".to_string()),
                        gftd_ui::dsl::Attribute::Number("width".to_string(), 300.0),
                        gftd_ui::dsl::Attribute::Number("height".to_string(), 30.0),
                        gftd_ui::dsl::Attribute::Style(Style {
                            margin_bottom: Some(20.0),
                            border_width: Some(1.0),
                            border_color: Some([0.7, 0.7, 0.7, 1.0]),
                            border_radius: Some(4.0),
                            padding: Some(8.0),
                            ..Default::default()
                        }),
                    ],
                    events: vec![create_change_event("email_changed", vec![])],
                    placeholder: "Enter your email".to_string(),
                    value: self.email.clone(),
                }
            )
            .with_child(
                // Gender field label
                Text::new("Gender:")
                    .with_style(Style {
                        margin_bottom: Some(5.0),
                        ..Default::default()
                    })
            )
            .with_child(
                // Radio button group container
                Container::new()
                    .with_layout(Layout {
                        direction: Direction::Vertical,
                        gap: Some(8.0),
                        margin_bottom: Some(20.0),
                        ..Default::default()
                    })
                    .with_child(
                        RadioButton::new("Male", "male", "gender")
                            .with_selected(self.gender == "male")
                            .with_on_change("gender_changed", None)
                    )
                    .with_child(
                        RadioButton::new("Female", "female", "gender")
                            .with_selected(self.gender == "female")
                            .with_on_change("gender_changed", None)
                    )
                    .with_child(
                        RadioButton::new("Other", "other", "gender")
                            .with_selected(self.gender == "other")
                            .with_on_change("gender_changed", None)
                    )
            )
            .with_child(
                // Terms checkbox
                Checkbox::new("I agree to the terms and conditions")
                    .with_checked(self.agree_terms)
                    .with_on_change("agree_terms_changed", None)
                    .with_style(Style {
                        margin_bottom: Some(10.0),
                        ..Default::default()
                    })
            )
            .with_child(
                // Newsletter checkbox
                Checkbox::new("Subscribe to newsletter")
                    .with_checked(self.subscribe_newsletter)
                    .with_on_change("subscribe_newsletter_changed", None)
                    .with_style(Style {
                        margin_bottom: Some(20.0),
                        ..Default::default()
                    })
            )
            .with_child(
                // Submit button
                Button::new("Submit")
                    .with_on_click("submit", None)
                    .with_style(Style {
                        background_color: Some([0.3, 0.6, 1.0, 1.0]),
                        text_color: Some([1.0, 1.0, 1.0, 1.0]),
                        padding: Some(10.0),
                        border_radius: Some(4.0),
                        margin_bottom: Some(20.0),
                        ..Default::default()
                    })
            )
            .with_child(
                // Performance toggle
                Button::new(if self.show_performance { "Hide Performance" } else { "Show Performance" })
                    .with_on_click("toggle_performance", None)
                    .with_style(Style {
                        background_color: Some([0.7, 0.7, 0.7, 1.0]),
                        text_color: Some([1.0, 1.0, 1.0, 1.0]),
                        padding: Some(8.0),
                        border_radius: Some(4.0),
                        ..Default::default()
                    })
            )
            .into()
    }
    
    fn subscriptions(&self) -> Sub<Self::Msg> {
        Sub::none()
    }
}

// Helper functions
fn create_change_event(event_id: &str, params: Vec<(String, String)>) -> UiEvent {
    let mut event_params = HashMap::new();
    for (key, value) in params {
        event_params.insert(key, value);
    }
    
    UiEvent {
        name: "change".to_string(),
        event_id: event_id.to_string(),
        params: event_params,
    }
}

// Main application
fn main() -> Result<()> {
    // Create a new application with the form model
    let mut app = Application::<FormModel, WgpuBackend>::new(WindowConfig {
        title: "Input Form Example".to_string(),
        width: 800,
        height: 600,
        ..Default::default()
    })?;
    
    // Register message handlers
    app.register_handler("name_changed", |params| {
        if let Some(value) = params.get("value") {
            FormMsg::NameChanged(value.clone())
        } else {
            FormMsg::Noop
        }
    });
    
    app.register_handler("email_changed", |params| {
        if let Some(value) = params.get("value") {
            FormMsg::EmailChanged(value.clone())
        } else {
            FormMsg::Noop
        }
    });
    
    app.register_handler("gender_changed", |params| {
        if let Some(value) = params.get("value") {
            FormMsg::GenderChanged(value.clone())
        } else {
            FormMsg::Noop
        }
    });
    
    app.register_handler("agree_terms_changed", |params| {
        if let Some(value) = params.get("checked") {
            FormMsg::AgreeTermsChanged(value == "true")
        } else {
            FormMsg::Noop
        }
    });
    
    app.register_handler("subscribe_newsletter_changed", |params| {
        if let Some(value) = params.get("checked") {
            FormMsg::SubscribeNewsletterChanged(value == "true")
        } else {
            FormMsg::Noop
        }
    });
    
    app.register_handler("submit", |_| FormMsg::Submit);
    app.register_handler("toggle_performance", |_| FormMsg::TogglePerformance);
    
    // Run the application
    app.run(|event| match event {
        Event::Window(WindowEvent::KeyDown { key, .. }) => {
            match key {
                Key::S => Some(FormMsg::TogglePerformance),
                _ => None,
            }
        }
        _ => None,
    })?;
    
    Ok(())
} 