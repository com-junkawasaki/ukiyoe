//! Animation System
//!
//! This module provides animation capabilities for UI components.

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use std::f32::consts::PI;
use crate::dsl::Color;
use std::collections::HashMap;

/// Animation easing function
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EasingFunction {
    /// Linear easing (constant speed)
    Linear,
    /// Ease in (slow start, fast end)
    EaseIn,
    /// Ease out (fast start, slow end)
    EaseOut,
    /// Ease in and out (slow start and end, fast middle)
    EaseInOut,
    /// Exponential ease in
    ExponentialEaseIn,
    /// Exponential ease out
    ExponentialEaseOut,
    /// Elastic effect
    Elastic,
    /// Bounce effect
    Bounce,
    /// Custom cubic bezier
    CubicBezier(f32, f32, f32, f32),
}

impl EasingFunction {
    /// Apply easing function to a normalized time value (0.0 to 1.0)
    pub fn apply(&self, t: f32) -> f32 {
        let t = t.max(0.0).min(1.0);
        
        match self {
            EasingFunction::Linear => t,
            EasingFunction::EaseIn => t * t,
            EasingFunction::EaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            EasingFunction::EaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            },
            EasingFunction::ExponentialEaseIn => {
                if t == 0.0 { 0.0 } else { t.powf(2.0) }
            },
            EasingFunction::ExponentialEaseOut => {
                if t == 1.0 { 1.0 } else { 1.0 - (-10.0 * t).exp2() }
            },
            EasingFunction::Elastic => {
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else {
                    let c4 = (2.0 * PI) / 3.0;
                    
                    -2.0_f32.powf(-10.0 * t) * f32::sin((t * 10.0 - 0.75) * c4) + 1.0
                }
            },
            EasingFunction::Bounce => {
                let n1 = 7.5625;
                let d1 = 2.75;
                
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let t = t - 1.5 / d1;
                    n1 * t * t + 0.75
                } else if t < 2.5 / d1 {
                    let t = t - 2.25 / d1;
                    n1 * t * t + 0.9375
                } else {
                    let t = t - 2.625 / d1;
                    n1 * t * t + 0.984375
                }
            },
            EasingFunction::CubicBezier(x1, y1, x2, y2) => {
                // Approximation of cubic bezier
                let cx = 3.0 * x1;
                let bx = 3.0 * (x2 - x1) - cx;
                let ax = 1.0 - cx - bx;
                
                let cy = 3.0 * y1;
                let by = 3.0 * (y2 - y1) - cy;
                let ay = 1.0 - cy - by;
                
                // Find t for given x using Newton-Raphson method
                let mut t_guess = t;
                for _ in 0..5 {
                    let x_guess = ((ax * t_guess + bx) * t_guess + cx) * t_guess;
                    let derivative = (3.0 * ax * t_guess + 2.0 * bx) * t_guess + cx;
                    if derivative.abs() < 0.0001 {
                        break;
                    }
                    t_guess = t_guess - (x_guess - t) / derivative;
                }
                
                // Calculate y value
                ((ay * t_guess + by) * t_guess + cy) * t_guess
            }
        }
    }
}

/// Animation property to animate
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AnimationProperty {
    /// Opacity (0.0 to 1.0)
    Opacity(f32, f32),
    /// Position X
    PositionX(f32, f32),
    /// Position Y
    PositionY(f32, f32),
    /// Scale X
    ScaleX(f32, f32),
    /// Scale Y
    ScaleY(f32, f32),
    /// Rotation (in degrees)
    Rotation(f32, f32),
    /// Width
    Width(f32, f32),
    /// Height
    Height(f32, f32),
    /// Color (R, G, B, A) - each component from 0.0 to 1.0
    Color([f32; 4], [f32; 4]),
    /// Custom property (name, from, to)
    Custom(String, f32, f32),
}

/// Animation configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    /// Animation properties to animate
    pub properties: Vec<AnimationProperty>,
    /// Duration of the animation in milliseconds
    pub duration: u32,
    /// Delay before starting the animation in milliseconds
    pub delay: u32,
    /// Easing function to use
    pub easing: EasingFunction,
    /// Whether the animation repeats
    pub repeat: bool,
    /// Number of repetitions (None for infinite)
    pub repeat_count: Option<u32>,
    /// Whether to alternate direction on repeat
    pub alternate: bool,
    /// Whether the animation is paused
    pub paused: bool,
}

impl Default for Animation {
    fn default() -> Self {
        Self {
            properties: Vec::new(),
            duration: 300,
            delay: 0,
            easing: EasingFunction::Linear,
            repeat: false,
            repeat_count: None,
            alternate: false,
            paused: false,
        }
    }
}

impl Animation {
    /// Create a new animation
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Add a property to animate
    pub fn with_property(mut self, property: AnimationProperty) -> Self {
        self.properties.push(property);
        self
    }
    
    /// Set the duration
    pub fn with_duration(mut self, duration_ms: u32) -> Self {
        self.duration = duration_ms;
        self
    }
    
    /// Set the delay
    pub fn with_delay(mut self, delay_ms: u32) -> Self {
        self.delay = delay_ms;
        self
    }
    
    /// Set the easing function
    pub fn with_easing(mut self, easing: EasingFunction) -> Self {
        self.easing = easing;
        self
    }
    
    /// Set whether the animation repeats
    pub fn with_repeat(mut self, repeat: bool) -> Self {
        self.repeat = repeat;
        self
    }
    
    /// Set the repeat count
    pub fn with_repeat_count(mut self, count: u32) -> Self {
        self.repeat_count = Some(count);
        self.repeat = true;
        self
    }
    
    /// Set whether the animation alternates direction
    pub fn with_alternate(mut self, alternate: bool) -> Self {
        self.alternate = alternate;
        self
    }
}

/// Animation state
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationState {
    /// The animation configuration
    pub animation: Animation,
    /// Current time in milliseconds
    pub current_time: u32,
    /// Whether the animation is running
    pub running: bool,
    /// Current iteration
    pub current_iteration: u32,
    /// Whether the animation is playing in reverse
    pub reverse: bool,
}

impl AnimationState {
    /// Create a new animation state
    pub fn new(animation: Animation) -> Self {
        Self {
            animation,
            current_time: 0,
            running: false,
            current_iteration: 0,
            reverse: false,
        }
    }
    
    /// Start the animation
    pub fn start(&mut self) {
        self.running = true;
        self.current_time = 0;
        self.current_iteration = 0;
        self.reverse = false;
    }
    
    /// Pause the animation
    pub fn pause(&mut self) {
        self.running = false;
    }
    
    /// Resume the animation
    pub fn resume(&mut self) {
        self.running = true;
    }
    
    /// Reset the animation
    pub fn reset(&mut self) {
        self.current_time = 0;
        self.current_iteration = 0;
        self.reverse = false;
    }
    
    /// Update the animation state
    pub fn update(&mut self, delta_time_ms: u32) -> bool {
        if !self.running {
            return false;
        }
        
        // Update time
        self.current_time += delta_time_ms;
        
        // Check if delay has passed
        if self.current_time <= self.animation.delay {
            return false;
        }
        
        // Calculate effective time (after delay)
        let effective_time = self.current_time - self.animation.delay;
        
        // Check if animation is complete
        if effective_time >= self.animation.duration {
            // Handle repetition
            if self.animation.repeat {
                if let Some(repeat_count) = self.animation.repeat_count {
                    if self.current_iteration >= repeat_count - 1 {
                        self.running = false;
                        return true;
                    }
                }
                
                self.current_iteration += 1;
                self.current_time = self.animation.delay + effective_time % self.animation.duration;
                
                // Handle alternating
                if self.animation.alternate {
                    self.reverse = !self.reverse;
                }
                
                return false;
            } else {
                self.running = false;
                return true;
            }
        }
        
        false
    }
    
    /// Get the current value for a property
    pub fn get_value(&self, property: &AnimationProperty) -> f32 {
        if !self.running || self.current_time <= self.animation.delay {
            // Return starting value if not started yet
            match property {
                AnimationProperty::Opacity(from, _) => *from,
                AnimationProperty::PositionX(from, _) => *from,
                AnimationProperty::PositionY(from, _) => *from,
                AnimationProperty::ScaleX(from, _) => *from,
                AnimationProperty::ScaleY(from, _) => *from,
                AnimationProperty::Rotation(from, _) => *from,
                AnimationProperty::Width(from, _) => *from,
                AnimationProperty::Height(from, _) => *from,
                AnimationProperty::Custom(_, from, _) => *from,
                AnimationProperty::Color(from, _) => from[0], // Just a placeholder, color needs special handling
            }
        } else {
            // Calculate effective time (after delay)
            let effective_time = self.current_time - self.animation.delay;
            
            // Calculate normalized time (0.0 to 1.0)
            let mut normalized_time = effective_time as f32 / self.animation.duration as f32;
            normalized_time = normalized_time.min(1.0);
            
            // Reverse if needed
            if self.reverse {
                normalized_time = 1.0 - normalized_time;
            }
            
            // Apply easing
            let eased_time = self.animation.easing.apply(normalized_time);
            
            // Calculate interpolated value
            match property {
                AnimationProperty::Opacity(from, to) => from + (to - from) * eased_time,
                AnimationProperty::PositionX(from, to) => from + (to - from) * eased_time,
                AnimationProperty::PositionY(from, to) => from + (to - from) * eased_time,
                AnimationProperty::ScaleX(from, to) => from + (to - from) * eased_time,
                AnimationProperty::ScaleY(from, to) => from + (to - from) * eased_time,
                AnimationProperty::Rotation(from, to) => from + (to - from) * eased_time,
                AnimationProperty::Width(from, to) => from + (to - from) * eased_time,
                AnimationProperty::Height(from, to) => from + (to - from) * eased_time,
                AnimationProperty::Custom(_, from, to) => from + (to - from) * eased_time,
                AnimationProperty::Color(from, to) => {
                    // Just return a placeholder, color needs special handling
                    from[0] + (to[0] - from[0]) * eased_time
                }
            }
        }
    }
    
    /// Get the current color value
    pub fn get_color_value(&self, property: &AnimationProperty) -> Option<[f32; 4]> {
        if let AnimationProperty::Color(from, to) = property {
            if !self.running || self.current_time <= self.animation.delay {
                Some(*from)
            } else {
                // Calculate effective time (after delay)
                let effective_time = self.current_time - self.animation.delay;
                
                // Calculate normalized time (0.0 to 1.0)
                let mut normalized_time = effective_time as f32 / self.animation.duration as f32;
                normalized_time = normalized_time.min(1.0);
                
                // Reverse if needed
                if self.reverse {
                    normalized_time = 1.0 - normalized_time;
                }
                
                // Apply easing
                let eased_time = self.animation.easing.apply(normalized_time);
                
                // Interpolate each color component
                Some([
                    from[0] + (to[0] - from[0]) * eased_time,
                    from[1] + (to[1] - from[1]) * eased_time,
                    from[2] + (to[2] - from[2]) * eased_time,
                    from[3] + (to[3] - from[3]) * eased_time,
                ])
            }
        } else {
            None
        }
    }
}

/// Transition type for element state changes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransitionType {
    /// Fade transition
    Fade,
    /// Slide transition
    Slide(SlideDirection),
    /// Scale transition
    Scale,
    /// Rotate transition
    Rotate,
}

/// Slide direction
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SlideDirection {
    /// From left to right
    FromLeft,
    /// From right to left
    FromRight,
    /// From top to bottom
    FromTop,
    /// From bottom to top
    FromBottom,
}

/// Transition configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transition {
    /// Transition type
    pub transition_type: TransitionType,
    /// Duration in milliseconds
    pub duration: u32,
    /// Easing function
    pub easing: EasingFunction,
}

impl Default for Transition {
    fn default() -> Self {
        Self {
            transition_type: TransitionType::Fade,
            duration: 300,
            easing: EasingFunction::EaseInOut,
        }
    }
}

impl Transition {
    /// Create a new transition
    pub fn new(transition_type: TransitionType) -> Self {
        Self {
            transition_type,
            ..Self::default()
        }
    }
    
    /// Set the duration
    pub fn with_duration(mut self, duration_ms: u32) -> Self {
        self.duration = duration_ms;
        self
    }
    
    /// Set the easing function
    pub fn with_easing(mut self, easing: EasingFunction) -> Self {
        self.easing = easing;
        self
    }
    
    /// Convert to animation
    pub fn to_animation(&self) -> Animation {
        let mut animation = Animation::new()
            .with_duration(self.duration)
            .with_easing(self.easing.clone());
            
        match &self.transition_type {
            TransitionType::Fade => {
                animation = animation.with_property(AnimationProperty::Opacity(0.0, 1.0));
            },
            TransitionType::Slide(direction) => {
                match direction {
                    SlideDirection::FromLeft => {
                        animation = animation.with_property(AnimationProperty::PositionX(-100.0, 0.0));
                    },
                    SlideDirection::FromRight => {
                        animation = animation.with_property(AnimationProperty::PositionX(100.0, 0.0));
                    },
                    SlideDirection::FromTop => {
                        animation = animation.with_property(AnimationProperty::PositionY(-100.0, 0.0));
                    },
                    SlideDirection::FromBottom => {
                        animation = animation.with_property(AnimationProperty::PositionY(100.0, 0.0));
                    },
                }
            },
            TransitionType::Scale => {
                animation = animation
                    .with_property(AnimationProperty::ScaleX(0.0, 1.0))
                    .with_property(AnimationProperty::ScaleY(0.0, 1.0));
            },
            TransitionType::Rotate => {
                animation = animation.with_property(AnimationProperty::Rotation(-90.0, 0.0));
            },
        }
        
        animation
    }
}

/// Animation manager
/// System for managing multiple animations and updating them collectively
#[derive(Debug, Default)]
pub struct AnimationManager {
    animations: HashMap<String, Animation>,
}

impl AnimationManager {
    /// Create a new animation manager
    pub fn new() -> Self {
        Self {
            animations: HashMap::new(),
        }
    }

    /// Add an animation
    pub fn add_animation(&mut self, id: &str, animation: Animation) {
        self.animations.insert(id.to_string(), animation);
    }

    /// Get an animation by ID
    pub fn get_animation(&self, id: &str) -> Option<&Animation> {
        self.animations.get(id)
    }

    /// Get a mutable animation by ID
    pub fn get_animation_mut(&mut self, id: &str) -> Option<&mut Animation> {
        self.animations.get_mut(id)
    }

    /// Start an animation
    pub fn start_animation(&mut self, id: &str) -> bool {
        if let Some(animation) = self.animations.get_mut(id) {
            animation.start();
            true
        } else {
            false
        }
    }

    /// Stop an animation
    pub fn stop_animation(&mut self, id: &str) -> bool {
        if let Some(animation) = self.animations.get_mut(id) {
            animation.stop();
            true
        } else {
            false
        }
    }

    /// Pause an animation
    pub fn pause_animation(&mut self, id: &str) -> bool {
        if let Some(animation) = self.animations.get_mut(id) {
            animation.pause();
            true
        } else {
            false
        }
    }

    /// Resume an animation
    pub fn resume_animation(&mut self, id: &str) -> bool {
        if let Some(animation) = self.animations.get_mut(id) {
            animation.resume();
            true
        } else {
            false
        }
    }

    /// Update all animations
    pub fn update(&mut self, elapsed_ms: u32) -> Vec<String> {
        let mut completed_animations = Vec::new();
        
        for (id, animation) in &mut self.animations {
            if animation.running && animation.update(elapsed_ms) {
                completed_animations.push(id.clone());
            }
        }
        
        completed_animations
    }

    /// Clean up completed animations
    pub fn cleanup(&mut self) {
        self.animations.retain(|(_, animation)| animation.running);
    }
} 