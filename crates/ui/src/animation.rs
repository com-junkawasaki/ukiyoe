//! Animation System
//!
//! This module provides animation capabilities for UI components.

use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};
use std::f32::consts::PI;
use std::collections::HashMap;
use std::collections::HashSet;

/// Animation easing function
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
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
    /// Sine ease in
    SineEaseIn,
    /// Sine ease out
    SineEaseOut,
    /// Sine ease in out
    SineEaseInOut,
    /// Quad ease in
    QuadEaseIn,
    /// Quad ease out
    QuadEaseOut,
    /// Quad ease in out
    QuadEaseInOut,
    /// Cubic ease in
    CubicEaseIn,
    /// Cubic ease out
    CubicEaseOut,
    /// Cubic ease in out
    CubicEaseInOut,
    /// Quart ease in
    QuartEaseIn,
    /// Quart ease out
    QuartEaseOut,
    /// Quart ease in out
    QuartEaseInOut,
    /// Quint ease in
    QuintEaseIn,
    /// Quint ease out
    QuintEaseOut,
    /// Quint ease in out
    QuintEaseInOut,
    /// Back ease in
    BackEaseIn,
    /// Back ease out
    BackEaseOut,
    /// Back ease in out
    BackEaseInOut,
    /// Elastic ease in
    ElasticEaseIn,
    /// Elastic ease out
    ElasticEaseOut,
    /// Elastic ease in out
    ElasticEaseInOut,
    /// Bounce ease in
    BounceEaseIn,
    /// Bounce ease out
    BounceEaseOut,
    /// Bounce ease in out
    BounceEaseInOut,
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
            },
            // Sine family
            EasingFunction::SineEaseIn => 1.0 - f32::cos((t * PI) / 2.0),
            EasingFunction::SineEaseOut => f32::sin((t * PI) / 2.0),
            EasingFunction::SineEaseInOut => -(f32::cos(PI * t) - 1.0) / 2.0,
            
            // Quad family
            EasingFunction::QuadEaseIn => t * t,
            EasingFunction::QuadEaseOut => 1.0 - (1.0 - t) * (1.0 - t),
            EasingFunction::QuadEaseInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            },
            
            // Cubic family
            EasingFunction::CubicEaseIn => t.powi(3),
            EasingFunction::CubicEaseOut => 1.0 - (1.0 - t).powi(3),
            EasingFunction::CubicEaseInOut => {
                if t < 0.5 {
                    4.0 * t.powi(3)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            },
            
            // Quart family
            EasingFunction::QuartEaseIn => t.powi(4),
            EasingFunction::QuartEaseOut => 1.0 - (1.0 - t).powi(4),
            EasingFunction::QuartEaseInOut => {
                if t < 0.5 {
                    8.0 * t.powi(4)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(4) / 2.0
                }
            },
            
            // Quint family
            EasingFunction::QuintEaseIn => t.powi(5),
            EasingFunction::QuintEaseOut => 1.0 - (1.0 - t).powi(5),
            EasingFunction::QuintEaseInOut => {
                if t < 0.5 {
                    16.0 * t.powi(5)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
                }
            },
            
            // Back family
            EasingFunction::BackEaseIn => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                
                C3 * t.powi(3) - C1 * t.powi(2)
            },
            EasingFunction::BackEaseOut => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                
                1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
            },
            EasingFunction::BackEaseInOut => {
                const C1: f32 = 1.70158;
                const C2: f32 = C1 * 1.525;
                
                if t < 0.5 {
                    ((2.0 * t).powi(2) * ((C2 + 1.0) * 2.0 * t - C2)) / 2.0
                } else {
                    ((2.0 * t - 2.0).powi(2) * ((C2 + 1.0) * (t * 2.0 - 2.0) + C2) + 2.0) / 2.0
                }
            },
            
            // Elastic family
            EasingFunction::ElasticEaseIn => {
                const C4: f32 = (2.0 * PI) / 3.0;
                
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else {
                    -(2.0_f32.powf(10.0 * t - 10.0)) * f32::sin((t * 10.0 - 10.75) * C4)
                }
            },
            EasingFunction::ElasticEaseOut => {
                const C4: f32 = (2.0 * PI) / 3.0;
                
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else {
                    2.0_f32.powf(-10.0 * t) * f32::sin((t * 10.0 - 0.75) * C4) + 1.0
                }
            },
            EasingFunction::ElasticEaseInOut => {
                const C5: f32 = (2.0 * PI) / 4.5;
                
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else if t < 0.5 {
                    -(2.0_f32.powf(20.0 * t - 10.0) * f32::sin((20.0 * t - 11.125) * C5)) / 2.0
                } else {
                    (2.0_f32.powf(-20.0 * t + 10.0) * f32::sin((20.0 * t - 11.125) * C5)) / 2.0 + 1.0
                }
            },
            
            // Bounce family
            EasingFunction::BounceEaseIn => {
                1.0 - Self::bounce_out(1.0 - t)
            },
            EasingFunction::BounceEaseOut => {
                Self::bounce_out(t)
            },
            EasingFunction::BounceEaseInOut => {
                if t < 0.5 {
                    (1.0 - Self::bounce_out(1.0 - 2.0 * t)) / 2.0
                } else {
                    (1.0 + Self::bounce_out(2.0 * t - 1.0)) / 2.0
                }
            },
        }
    }
    
    /// Helper function for bounce easing
    fn bounce_out(x: f32) -> f32 {
        const N1: f32 = 7.5625;
        const D1: f32 = 2.75;
        
        if x < 1.0 / D1 {
            N1 * x * x
        } else if x < 2.0 / D1 {
            let x = x - 1.5 / D1;
            N1 * x * x + 0.75
        } else if x < 2.5 / D1 {
            let x = x - 2.25 / D1;
            N1 * x * x + 0.9375
        } else {
            let x = x - 2.625 / D1;
            N1 * x * x + 0.984375
        }
    }
    
    /// Get string representation of the easing function
    pub fn as_str(&self) -> &'static str {
        match self {
            EasingFunction::Linear => "linear",
            EasingFunction::EaseIn => "ease-in",
            EasingFunction::EaseOut => "ease-out",
            EasingFunction::EaseInOut => "ease-in-out",
            EasingFunction::ExponentialEaseIn => "exponential-ease-in",
            EasingFunction::ExponentialEaseOut => "exponential-ease-out",
            EasingFunction::Elastic => "elastic",
            EasingFunction::Bounce => "bounce",
            EasingFunction::CubicBezier(_, _, _, _) => "cubic-bezier",
            EasingFunction::SineEaseIn => "sine-ease-in",
            EasingFunction::SineEaseOut => "sine-ease-out",
            EasingFunction::SineEaseInOut => "sine-ease-in-out",
            EasingFunction::QuadEaseIn => "quad-ease-in",
            EasingFunction::QuadEaseOut => "quad-ease-out",
            EasingFunction::QuadEaseInOut => "quad-ease-in-out",
            EasingFunction::CubicEaseIn => "cubic-ease-in",
            EasingFunction::CubicEaseOut => "cubic-ease-out",
            EasingFunction::CubicEaseInOut => "cubic-ease-in-out",
            EasingFunction::QuartEaseIn => "quart-ease-in",
            EasingFunction::QuartEaseOut => "quart-ease-out",
            EasingFunction::QuartEaseInOut => "quart-ease-in-out",
            EasingFunction::QuintEaseIn => "quint-ease-in",
            EasingFunction::QuintEaseOut => "quint-ease-out",
            EasingFunction::QuintEaseInOut => "quint-ease-in-out",
            EasingFunction::BackEaseIn => "back-ease-in",
            EasingFunction::BackEaseOut => "back-ease-out",
            EasingFunction::BackEaseInOut => "back-ease-in-out",
            EasingFunction::ElasticEaseIn => "elastic-ease-in",
            EasingFunction::ElasticEaseOut => "elastic-ease-out",
            EasingFunction::ElasticEaseInOut => "elastic-ease-in-out",
            EasingFunction::BounceEaseIn => "bounce-ease-in",
            EasingFunction::BounceEaseOut => "bounce-ease-out",
            EasingFunction::BounceEaseInOut => "bounce-ease-in-out",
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
    /// アニメーションの優先度
    pub priority: AnimationPriority,
}

/// アニメーションの優先度レベル
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum AnimationPriority {
    /// 最低優先度（負荷が高い場合にスキップされる可能性が最も高い）
    VeryLow = 0,
    /// 低優先度
    Low = 1,
    /// 通常優先度（デフォルト）
    Normal = 2,
    /// 高優先度
    High = 3,
    /// 最高優先度（常に実行される）
    Critical = 4,
}

impl Default for AnimationPriority {
    fn default() -> Self {
        Self::Normal
    }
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
            priority: AnimationPriority::Normal,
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
    
    /// アニメーションの優先度を設定
    pub fn with_priority(mut self, priority: AnimationPriority) -> Self {
        self.priority = priority;
        self
    }
    
    /// Start the animation
    pub fn start(&mut self) {
        self.paused = false;
    }
    
    /// Stop the animation
    pub fn stop(&mut self) {
        self.paused = true;
    }
    
    /// Pause the animation
    pub fn pause(&mut self) {
        self.paused = true;
    }
    
    /// Resume the animation
    pub fn resume(&mut self) {
        self.paused = false;
    }
    
    /// Update the animation with elapsed time in milliseconds
    /// Returns true if the animation is completed
    pub fn update(&mut self, _elapsed_ms: u32) -> bool {
        // This is a simplified implementation
        // In a real implementation, this would track progress
        !self.paused
    }
    
    /// Check if the animation is running
    pub fn running(&self) -> bool {
        !self.paused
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
            if animation.running() && animation.update(elapsed_ms) {
                completed_animations.push(id.clone());
            }
        }
        
        completed_animations
    }

    /// Clean up completed animations
    pub fn cleanup(&mut self) {
        self.animations.retain(|_, animation| animation.running());
    }
}

/// Keyframe for keyframe animation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Keyframe {
    /// Offset in the animation timeline (0.0 to 1.0)
    pub offset: f32,
    /// Properties at this keyframe
    pub properties: Vec<(String, f32)>,
    /// Color properties at this keyframe (property name, RGBA)
    pub color_properties: Vec<(String, [f32; 4])>,
    /// Easing function to use for the segment starting at this keyframe
    pub easing: Option<EasingFunction>,
}

impl Keyframe {
    /// Create a new keyframe at the given offset
    pub fn new(offset: f32) -> Self {
        Self {
            offset: offset.clamp(0.0, 1.0),
            properties: Vec::new(),
            color_properties: Vec::new(),
            easing: None,
        }
    }

    /// Add a property to this keyframe
    pub fn with_property(mut self, name: impl Into<String>, value: f32) -> Self {
        self.properties.push((name.into(), value));
        self
    }

    /// Add a color property to this keyframe
    pub fn with_color_property(mut self, name: impl Into<String>, color: [f32; 4]) -> Self {
        self.color_properties.push((name.into(), color));
        self
    }

    /// Set the easing function for this keyframe
    pub fn with_easing(mut self, easing: EasingFunction) -> Self {
        self.easing = Some(easing);
        self
    }
}

/// Keyframe animation configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct KeyframeAnimation {
    /// Array of keyframes
    pub keyframes: Vec<Keyframe>,
    /// Duration of the animation in milliseconds
    pub duration: u32,
    /// Delay before starting the animation in milliseconds
    pub delay: u32,
    /// Default easing function when not specified in keyframes
    pub default_easing: EasingFunction,
    /// Whether the animation repeats
    pub repeat: bool,
    /// Number of repetitions (None for infinite)
    pub repeat_count: Option<u32>,
    /// Whether to alternate direction on repeat
    pub alternate: bool,
    /// Whether the animation is paused
    pub paused: bool,
}

impl Default for KeyframeAnimation {
    fn default() -> Self {
        Self {
            keyframes: Vec::new(),
            duration: 1000,
            delay: 0,
            default_easing: EasingFunction::Linear,
            repeat: false,
            repeat_count: None,
            alternate: false,
            paused: false,
        }
    }
}

impl KeyframeAnimation {
    /// Create a new keyframe animation
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Add a keyframe to the animation
    pub fn with_keyframe(mut self, keyframe: Keyframe) -> Self {
        self.keyframes.push(keyframe);
        // Sort keyframes by offset
        self.keyframes.sort_by(|a, b| a.offset.partial_cmp(&b.offset).unwrap());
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
    
    /// Set the default easing function
    pub fn with_default_easing(mut self, easing: EasingFunction) -> Self {
        self.default_easing = easing;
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
    
    /// Create keyframe animation from preset
    pub fn from_preset(preset: KeyframePreset) -> Self {
        match preset {
            KeyframePreset::Bounce => {
                Self::new()
                    .with_keyframe(Keyframe::new(0.0).with_property("transform", 0.0))
                    .with_keyframe(Keyframe::new(0.2).with_property("transform", -10.0).with_easing(EasingFunction::EaseInOut))
                    .with_keyframe(Keyframe::new(0.4).with_property("transform", 0.0).with_easing(EasingFunction::EaseInOut))
                    .with_keyframe(Keyframe::new(0.6).with_property("transform", -5.0).with_easing(EasingFunction::EaseInOut))
                    .with_keyframe(Keyframe::new(0.8).with_property("transform", 0.0).with_easing(EasingFunction::EaseInOut))
                    .with_keyframe(Keyframe::new(1.0).with_property("transform", 0.0))
                    .with_duration(1000)
            },
            KeyframePreset::Pulse => {
                Self::new()
                    .with_keyframe(Keyframe::new(0.0).with_property("scale", 1.0))
                    .with_keyframe(Keyframe::new(0.5).with_property("scale", 1.1).with_easing(EasingFunction::EaseInOut))
                    .with_keyframe(Keyframe::new(1.0).with_property("scale", 1.0).with_easing(EasingFunction::EaseInOut))
                    .with_duration(1000)
            },
            KeyframePreset::Shake => {
                Self::new()
                    .with_keyframe(Keyframe::new(0.0).with_property("translateX", 0.0))
                    .with_keyframe(Keyframe::new(0.1).with_property("translateX", -10.0))
                    .with_keyframe(Keyframe::new(0.2).with_property("translateX", 10.0))
                    .with_keyframe(Keyframe::new(0.3).with_property("translateX", -8.0))
                    .with_keyframe(Keyframe::new(0.4).with_property("translateX", 8.0))
                    .with_keyframe(Keyframe::new(0.5).with_property("translateX", -5.0))
                    .with_keyframe(Keyframe::new(0.6).with_property("translateX", 5.0))
                    .with_keyframe(Keyframe::new(0.7).with_property("translateX", -2.0))
                    .with_keyframe(Keyframe::new(0.8).with_property("translateX", 2.0))
                    .with_keyframe(Keyframe::new(1.0).with_property("translateX", 0.0))
                    .with_duration(800)
            },
            KeyframePreset::HeartBeat => {
                Self::new()
                    .with_keyframe(Keyframe::new(0.0).with_property("scale", 1.0))
                    .with_keyframe(Keyframe::new(0.14).with_property("scale", 1.3).with_easing(EasingFunction::EaseOut))
                    .with_keyframe(Keyframe::new(0.28).with_property("scale", 1.0).with_easing(EasingFunction::EaseInOut))
                    .with_keyframe(Keyframe::new(0.42).with_property("scale", 1.3).with_easing(EasingFunction::EaseOut))
                    .with_keyframe(Keyframe::new(0.7).with_property("scale", 1.0).with_easing(EasingFunction::EaseInOut))
                    .with_keyframe(Keyframe::new(1.0).with_property("scale", 1.0))
                    .with_duration(1500)
            },
            KeyframePreset::FadeIn => {
                Self::new()
                    .with_keyframe(Keyframe::new(0.0).with_property("opacity", 0.0))
                    .with_keyframe(Keyframe::new(1.0).with_property("opacity", 1.0).with_easing(EasingFunction::EaseInOut))
                    .with_duration(1000)
            },
            KeyframePreset::FadeOut => {
                Self::new()
                    .with_keyframe(Keyframe::new(0.0).with_property("opacity", 1.0))
                    .with_keyframe(Keyframe::new(1.0).with_property("opacity", 0.0).with_easing(EasingFunction::EaseInOut))
                    .with_duration(1000)
            },
        }
    }
}

/// Keyframe animation state
#[derive(Debug, Clone, PartialEq)]
pub struct KeyframeAnimationState {
    /// The animation configuration
    pub animation: KeyframeAnimation,
    /// Current time in milliseconds
    pub current_time: u32,
    /// Whether the animation is running
    pub running: bool,
    /// Current iteration
    pub current_iteration: u32,
    /// Whether the animation is playing in reverse
    pub reverse: bool,
}

impl KeyframeAnimationState {
    /// Create a new keyframe animation state
    pub fn new(animation: KeyframeAnimation) -> Self {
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
        self.running = false;
    }
    
    /// Update the animation state with the given delta time
    pub fn update(&mut self, delta_time_ms: u32) -> bool {
        if !self.running {
            return false;
        }
        
        // Handle delay
        if self.current_time < self.animation.delay {
            self.current_time += delta_time_ms;
            if self.current_time < self.animation.delay {
                return false;
            }
            
            // Adjust time if we went past the delay
            let overflow = self.current_time - self.animation.delay;
            self.current_time = self.animation.delay;
            return self.update(overflow);
        }
        
        // Update current time
        self.current_time += delta_time_ms;
        
        // Check if animation completed
        let effective_time = self.current_time - self.animation.delay;
        let duration = self.animation.duration;
        
        if effective_time >= duration {
            // Handle completion
            if self.animation.repeat && (self.animation.repeat_count.is_none() || 
                                       self.current_iteration + 1 < self.animation.repeat_count.unwrap()) {
                // Continue to next iteration
                self.current_iteration += 1;
                self.current_time = self.animation.delay + (effective_time % duration);
                
                // Handle alternating direction
                if self.animation.alternate {
                    self.reverse = !self.reverse;
                }
                
                return false;
            } else {
                // Animation fully completed
                self.current_time = self.animation.delay + duration;
                self.running = false;
                return true;
            }
        }
        
        return false;
    }
    
    /// Get the value of a property at the current time
    pub fn get_property_value(&self, property_name: &str) -> Option<f32> {
        if self.animation.keyframes.is_empty() {
            return None;
        }
        
        // Calculate normalized time (0.0 to 1.0)
        let effective_time = self.current_time.saturating_sub(self.animation.delay) as f32;
        let mut normalized_time = effective_time / self.animation.duration as f32;
        
        if normalized_time >= 1.0 {
            normalized_time = 1.0;
        }
        
        // Handle reverse animation
        if self.reverse {
            normalized_time = 1.0 - normalized_time;
        }
        
        // Find the keyframes that bracket the current time
        let mut prev_keyframe = &self.animation.keyframes[0];
        let mut next_keyframe = prev_keyframe;
        
        for keyframe in &self.animation.keyframes {
            if keyframe.offset <= normalized_time {
                prev_keyframe = keyframe;
            }
            if keyframe.offset > normalized_time {
                next_keyframe = keyframe;
                break;
            }
            if keyframe.offset == normalized_time {
                // Exact match, return the value directly
                for (name, value) in &keyframe.properties {
                    if name == property_name {
                        return Some(*value);
                    }
                }
            }
        }
        
        // If prev and next are the same, use the last keyframe value
        if prev_keyframe.offset == next_keyframe.offset {
            for (name, value) in &prev_keyframe.properties {
                if name == property_name {
                    return Some(*value);
                }
            }
            return None;
        }
        
        // Interpolate between keyframes
        let mut prev_value = None;
        for (name, value) in &prev_keyframe.properties {
            if name == property_name {
                prev_value = Some(*value);
                break;
            }
        }
        
        let mut next_value = None;
        for (name, value) in &next_keyframe.properties {
            if name == property_name {
                next_value = Some(*value);
                break;
            }
        }
        
        if prev_value.is_none() || next_value.is_none() {
            return prev_value.or(next_value);
        }
        
        // Interpolate using the easing function
        let segment_position = (normalized_time - prev_keyframe.offset) / 
                              (next_keyframe.offset - prev_keyframe.offset);
        
        let easing = prev_keyframe.easing.unwrap_or(self.animation.default_easing);
        let t = easing.apply(segment_position);
        
        Some(prev_value.unwrap() + (next_value.unwrap() - prev_value.unwrap()) * t)
    }
    
    /// Get the value of a color property at the current time
    pub fn get_color_property_value(&self, property_name: &str) -> Option<[f32; 4]> {
        if self.animation.keyframes.is_empty() {
            return None;
        }
        
        // Calculate normalized time (0.0 to 1.0)
        let effective_time = self.current_time.saturating_sub(self.animation.delay) as f32;
        let mut normalized_time = effective_time / self.animation.duration as f32;
        
        if normalized_time >= 1.0 {
            normalized_time = 1.0;
        }
        
        // Handle reverse animation
        if self.reverse {
            normalized_time = 1.0 - normalized_time;
        }
        
        // Find the keyframes that bracket the current time
        let mut prev_keyframe = &self.animation.keyframes[0];
        let mut next_keyframe = prev_keyframe;
        
        for keyframe in &self.animation.keyframes {
            if keyframe.offset <= normalized_time {
                prev_keyframe = keyframe;
            }
            if keyframe.offset > normalized_time {
                next_keyframe = keyframe;
                break;
            }
            if keyframe.offset == normalized_time {
                // Exact match, return the value directly
                for (name, color) in &keyframe.color_properties {
                    if name == property_name {
                        return Some(*color);
                    }
                }
            }
        }
        
        // If prev and next are the same, use the last keyframe value
        if prev_keyframe.offset == next_keyframe.offset {
            for (name, color) in &prev_keyframe.color_properties {
                if name == property_name {
                    return Some(*color);
                }
            }
            return None;
        }
        
        // Interpolate between keyframes
        let mut prev_color = None;
        for (name, color) in &prev_keyframe.color_properties {
            if name == property_name {
                prev_color = Some(*color);
                break;
            }
        }
        
        let mut next_color = None;
        for (name, color) in &next_keyframe.color_properties {
            if name == property_name {
                next_color = Some(*color);
                break;
            }
        }
        
        if prev_color.is_none() || next_color.is_none() {
            return prev_color.or(next_color);
        }
        
        // Interpolate using the easing function
        let segment_position = (normalized_time - prev_keyframe.offset) / 
                              (next_keyframe.offset - prev_keyframe.offset);
        
        let easing = prev_keyframe.easing.unwrap_or(self.animation.default_easing);
        let t = easing.apply(segment_position);
        
        let p = prev_color.unwrap();
        let n = next_color.unwrap();
        
        Some([
            p[0] + (n[0] - p[0]) * t,
            p[1] + (n[1] - p[1]) * t,
            p[2] + (n[2] - p[2]) * t,
            p[3] + (n[3] - p[3]) * t,
        ])
    }
}

/// Keyframe animation presets
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KeyframePreset {
    /// Bounce animation
    Bounce,
    /// Pulse animation
    Pulse,
    /// Shake animation
    Shake,
    /// Heart beat animation
    HeartBeat,
    /// Fade in animation
    FadeIn,
    /// Fade out animation
    FadeOut,
}

/// Animation manager with keyframe support
#[derive(Debug, Clone)]
pub struct EnhancedAnimationManager {
    animations: HashMap<String, Animation>,
    keyframe_animations: HashMap<String, KeyframeAnimation>,
    animation_states: HashMap<String, AnimationState>,
    keyframe_animation_states: HashMap<String, KeyframeAnimationState>,
}

impl EnhancedAnimationManager {
    /// Create a new animation manager
    pub fn new() -> Self {
        Self {
            animations: HashMap::new(),
            keyframe_animations: HashMap::new(),
            animation_states: HashMap::new(),
            keyframe_animation_states: HashMap::new(),
        }
    }
    
    /// Add a standard animation
    pub fn add_animation(&mut self, id: &str, animation: Animation) {
        self.animations.insert(id.to_string(), animation);
    }
    
    /// Add a keyframe animation
    pub fn add_keyframe_animation(&mut self, id: &str, animation: KeyframeAnimation) {
        self.keyframe_animations.insert(id.to_string(), animation);
    }
    
    /// Get a standard animation
    pub fn get_animation(&self, id: &str) -> Option<&Animation> {
        self.animations.get(id)
    }
    
    /// Get a keyframe animation
    pub fn get_keyframe_animation(&self, id: &str) -> Option<&KeyframeAnimation> {
        self.keyframe_animations.get(id)
    }
    
    /// Start a standard animation
    pub fn start_animation(&mut self, id: &str) -> bool {
        if let Some(animation) = self.animations.get(id) {
            let state = AnimationState::new(animation.clone());
            let mut state = if let Some(existing_state) = self.animation_states.get_mut(id) {
                existing_state.animation = animation.clone();
                existing_state.reset();
                existing_state
            } else {
                let mut state = AnimationState::new(animation.clone());
                self.animation_states.insert(id.to_string(), state);
                self.animation_states.get_mut(id).unwrap()
            };
            state.start();
            true
        } else {
            false
        }
    }
    
    /// Start a keyframe animation
    pub fn start_keyframe_animation(&mut self, id: &str) -> bool {
        if let Some(animation) = self.keyframe_animations.get(id) {
            let mut state = if let Some(existing_state) = self.keyframe_animation_states.get_mut(id) {
                existing_state.animation = animation.clone();
                existing_state.reset();
                existing_state
            } else {
                let state = KeyframeAnimationState::new(animation.clone());
                self.keyframe_animation_states.insert(id.to_string(), state);
                self.keyframe_animation_states.get_mut(id).unwrap()
            };
            state.start();
            true
        } else {
            false
        }
    }
    
    /// Update all animations and return completed animation IDs
    pub fn update(&mut self, elapsed_ms: u32) -> (Vec<String>, Vec<String>) {
        let mut completed_standard = Vec::new();
        let mut completed_keyframe = Vec::new();
        
        // Update standard animations
        for (id, state) in &mut self.animation_states {
            if state.running && state.update(elapsed_ms) {
                completed_standard.push(id.clone());
            }
        }
        
        // Update keyframe animations
        for (id, state) in &mut self.keyframe_animation_states {
            if state.running && state.update(elapsed_ms) {
                completed_keyframe.push(id.clone());
            }
        }
        
        (completed_standard, completed_keyframe)
    }
    
    /// Clean up completed animations
    pub fn cleanup(&mut self) {
        self.animation_states.retain(|_, state| state.running);
        self.keyframe_animation_states.retain(|_, state| state.running);
    }
}

/// Animation sequence for chaining multiple animations
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationSequence {
    /// List of animations to play in sequence
    pub animations: Vec<Animation>,
    /// Current animation index
    pub current_index: usize,
    /// Whether to loop the sequence
    pub loop_sequence: bool,
    /// Whether the sequence is paused
    pub paused: bool,
}

impl Default for AnimationSequence {
    fn default() -> Self {
        Self {
            animations: Vec::new(),
            current_index: 0,
            loop_sequence: false,
            paused: false,
        }
    }
}

impl AnimationSequence {
    /// Create a new animation sequence
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Add an animation to the sequence
    pub fn add_animation(mut self, animation: Animation) -> Self {
        self.animations.push(animation);
        self
    }
    
    /// Set whether to loop the sequence
    pub fn with_loop(mut self, loop_sequence: bool) -> Self {
        self.loop_sequence = loop_sequence;
        self
    }
    
    /// Reset the sequence to the beginning
    pub fn reset(&mut self) {
        self.current_index = 0;
    }
    
    /// Start playing the sequence
    pub fn start(&mut self) {
        self.paused = false;
    }
    
    /// Pause the sequence
    pub fn pause(&mut self) {
        self.paused = true;
    }
    
    /// Resume playing the sequence
    pub fn resume(&mut self) {
        self.paused = false;
    }
}

/// State of an animation sequence
#[derive(Debug, Clone)]
pub struct AnimationSequenceState {
    /// The animation sequence
    pub sequence: AnimationSequence,
    /// State of the current animation
    pub current_state: AnimationState,
    /// Whether the sequence is complete
    pub completed: bool,
}

impl AnimationSequenceState {
    /// Create a new animation sequence state
    pub fn new(sequence: AnimationSequence) -> Self {
        if sequence.animations.is_empty() {
            // Create an empty animation state if there are no animations
            Self {
                sequence,
                current_state: AnimationState::new(Animation::default()),
                completed: true,
            }
        } else {
            // Create a state for the first animation
            Self {
                current_state: AnimationState::new(sequence.animations[0].clone()),
                sequence,
                completed: false,
            }
        }
    }
    
    /// Start the animation sequence
    pub fn start(&mut self) {
        if self.sequence.animations.is_empty() {
            return;
        }
        
        self.sequence.paused = false;
        self.completed = false;
        self.sequence.current_index = 0;
        self.current_state = AnimationState::new(self.sequence.animations[0].clone());
        self.current_state.start();
    }
    
    /// Pause the animation sequence
    pub fn pause(&mut self) {
        self.sequence.paused = true;
        self.current_state.pause();
    }
    
    /// Resume the animation sequence
    pub fn resume(&mut self) {
        self.sequence.paused = false;
        self.current_state.resume();
    }
    
    /// Reset the animation sequence
    pub fn reset(&mut self) {
        if self.sequence.animations.is_empty() {
            return;
        }
        
        self.sequence.current_index = 0;
        self.current_state = AnimationState::new(self.sequence.animations[0].clone());
        self.completed = false;
    }
    
    /// Update the animation sequence
    /// Returns true if the entire sequence has completed
    pub fn update(&mut self, delta_time_ms: u32) -> bool {
        if self.sequence.animations.is_empty() || self.sequence.paused || self.completed {
            return self.completed;
        }
        
        // Update the current animation
        let animation_completed = self.current_state.update(delta_time_ms);
        
        // If the current animation is complete, move to the next one
        if animation_completed {
            self.sequence.current_index += 1;
            
            // Check if we've reached the end of the sequence
            if self.sequence.current_index >= self.sequence.animations.len() {
                if self.sequence.loop_sequence {
                    // If looping, go back to the beginning
                    self.sequence.current_index = 0;
                    self.current_state = AnimationState::new(self.sequence.animations[0].clone());
                    self.current_state.start();
                    return false;
                } else {
                    // If not looping, mark the sequence as complete
                    self.completed = true;
                    return true;
                }
            } else {
                // Move to the next animation
                self.current_state = AnimationState::new(
                    self.sequence.animations[self.sequence.current_index].clone()
                );
                self.current_state.start();
            }
        }
        
        false
    }
    
    /// Get the current animation progress (0.0 to 1.0)
    pub fn get_progress(&self) -> f32 {
        if self.sequence.animations.is_empty() {
            return 1.0;
        }
        
        let current_progress = self.current_state.current_time as f32 
            / self.current_state.animation.duration as f32;
        
        // Calculate overall progress
        let completed_animations = self.sequence.current_index as f32;
        let total_animations = self.sequence.animations.len() as f32;
        
        (completed_animations + current_progress) / total_animations
    }
    
    /// Get the value for a property from the current animation
    pub fn get_value(&self, property: &AnimationProperty) -> f32 {
        self.current_state.get_value(property)
    }
    
    /// Get the color value for a property from the current animation
    pub fn get_color_value(&self, property: &AnimationProperty) -> Option<[f32; 4]> {
        self.current_state.get_color_value(property)
    }
}

/// Extended animation manager that supports sequences
#[derive(Debug, Default)]
pub struct SequenceAnimationManager {
    /// Animation sequences
    sequences: HashMap<String, AnimationSequence>,
    /// Animation sequence states
    sequence_states: HashMap<String, AnimationSequenceState>,
}

impl SequenceAnimationManager {
    /// Create a new sequence animation manager
    pub fn new() -> Self {
        Self {
            sequences: HashMap::new(),
            sequence_states: HashMap::new(),
        }
    }
    
    /// Add an animation sequence
    pub fn add_sequence(&mut self, id: &str, sequence: AnimationSequence) {
        self.sequences.insert(id.to_string(), sequence);
    }
    
    /// Get an animation sequence
    pub fn get_sequence(&self, id: &str) -> Option<&AnimationSequence> {
        self.sequences.get(id)
    }
    
    /// Get a mutable animation sequence
    pub fn get_sequence_mut(&mut self, id: &str) -> Option<&mut AnimationSequence> {
        self.sequences.get_mut(id)
    }
    
    /// Start an animation sequence
    pub fn start_sequence(&mut self, id: &str) -> bool {
        if let Some(sequence) = self.sequences.get(id) {
            let state = AnimationSequenceState::new(sequence.clone());
            let mut state_mut = state;
            state_mut.start();
            self.sequence_states.insert(id.to_string(), state_mut);
            true
        } else {
            false
        }
    }
    
    /// Stop an animation sequence
    pub fn stop_sequence(&mut self, id: &str) -> bool {
        self.sequence_states.remove(id).is_some()
    }
    
    /// Pause an animation sequence
    pub fn pause_sequence(&mut self, id: &str) -> bool {
        if let Some(state) = self.sequence_states.get_mut(id) {
            state.pause();
            true
        } else {
            false
        }
    }
    
    /// Resume an animation sequence
    pub fn resume_sequence(&mut self, id: &str) -> bool {
        if let Some(state) = self.sequence_states.get_mut(id) {
            state.resume();
            true
        } else {
            false
        }
    }
    
    /// Update all animation sequences
    /// Returns a list of completed sequence IDs
    pub fn update(&mut self, elapsed_ms: u32) -> Vec<String> {
        let mut completed = Vec::new();
        let keys: Vec<String> = self.sequence_states.keys().cloned().collect();
        
        for id in keys {
            if let Some(state) = self.sequence_states.get_mut(&id) {
                if state.update(elapsed_ms) {
                    completed.push(id.clone());
                }
            }
        }
        
        completed
    }
    
    /// Remove completed sequences
    pub fn cleanup(&mut self) {
        self.sequence_states.retain(|_, state| !state.completed);
    }
}

/// アニメーションバッチ
/// 複数のアニメーションを効率的に管理し、一括更新するためのバッチ処理システム
#[derive(Debug, Default)]
pub struct AnimationBatch {
    /// グループ化されたアニメーション
    /// キーはグループID、値はそのグループに属するアニメーションID集合
    groups: HashMap<String, HashSet<String>>,
    /// アニメーション状態のキャッシュ
    /// キーはアニメーションID、値はその状態
    states: HashMap<String, AnimationState>,
    /// アニメーション定義
    /// キーはアニメーションID、値はアニメーション定義
    definitions: HashMap<String, Animation>,
    /// 最終更新時のタイムスタンプ（ミリ秒）
    last_update_time: u128,
    /// 更新間隔の制限（ミリ秒）- この値よりも短い間隔の更新はスキップする
    throttle_ms: Option<u32>,
    /// パフォーマンス統計情報
    performance_stats: AnimationPerformanceStats,
    /// システム負荷レベル（0.0 - 1.0）
    system_load: f32,
    /// 値キャッシュプール
    value_pool: AnimationValuePool,
}

/// アニメーションパフォーマンス統計情報
#[derive(Debug, Default, Clone, Copy)]
pub struct AnimationPerformanceStats {
    /// 実行中のアニメーション数
    pub active_animations: usize,
    /// スキップされた更新回数
    pub skipped_updates: usize,
    /// 最後の更新にかかった時間（マイクロ秒）
    pub last_update_time_us: u128,
    /// 平均更新時間（マイクロ秒）
    pub avg_update_time_us: u128,
    /// 合計サンプル数
    sample_count: usize,
}

impl AnimationBatch {
    /// 新しいアニメーションバッチを作成
    pub fn new() -> Self {
        Self {
            groups: HashMap::new(),
            states: HashMap::new(),
            definitions: HashMap::new(),
            last_update_time: 0,
            throttle_ms: None,
            performance_stats: AnimationPerformanceStats::default(),
            system_load: 0.0,
            value_pool: AnimationValuePool::new(),
        }
    }

    /// 更新間隔の制限を設定
    pub fn with_throttle(mut self, throttle_ms: u32) -> Self {
        self.throttle_ms = Some(throttle_ms);
        self
    }

    /// アニメーションを追加
    pub fn add_animation(&mut self, id: &str, animation: Animation) {
        self.definitions.insert(id.to_string(), animation.clone());
        self.states.insert(id.to_string(), AnimationState::new(animation));
    }

    /// アニメーションをグループに追加
    pub fn add_to_group(&mut self, group_id: &str, animation_id: &str) {
        self.groups.entry(group_id.to_string())
            .or_insert_with(HashSet::new)
            .insert(animation_id.to_string());
    }

    /// アニメーションを開始
    pub fn start_animation(&mut self, id: &str) -> bool {
        if let Some(state) = self.states.get_mut(id) {
            state.start();
            true
        } else {
            false
        }
    }

    /// グループ内のすべてのアニメーションを開始
    pub fn start_group(&mut self, group_id: &str) -> bool {
        if let Some(group) = self.groups.get(group_id).cloned() {
            for id in group {
                self.start_animation(&id);
            }
            true
        } else {
            false
        }
    }

    /// アニメーションを一時停止
    pub fn pause_animation(&mut self, id: &str) -> bool {
        if let Some(state) = self.states.get_mut(id) {
            state.pause();
            true
        } else {
            false
        }
    }

    /// アニメーションを再開
    pub fn resume_animation(&mut self, id: &str) -> bool {
        if let Some(state) = self.states.get_mut(id) {
            state.resume();
            true
        } else {
            false
        }
    }

    /// アニメーションをリセット
    pub fn reset_animation(&mut self, id: &str) -> bool {
        if let Some(state) = self.states.get_mut(id) {
            state.reset();
            true
        } else {
            false
        }
    }

    /// アニメーションの状態を取得
    pub fn get_state(&self, id: &str) -> Option<&AnimationState> {
        self.states.get(id)
    }

    /// アニメーションの定義を取得
    pub fn get_definition(&self, id: &str) -> Option<&Animation> {
        self.definitions.get(id)
    }

    /// パフォーマンス統計情報を取得
    pub fn get_performance_stats(&self) -> AnimationPerformanceStats {
        self.performance_stats.clone()
    }

    /// 現在のシステム負荷レベルを設定
    /// 0.0 (低負荷) から 1.0 (最大負荷) の範囲
    pub fn set_system_load(&mut self, load: f32) {
        self.system_load = load.clamp(0.0, 1.0);
    }

    /// 負荷に基づいて優先度閾値を取得
    /// 返される優先度以上のアニメーションのみが実行される
    fn get_priority_threshold(&self) -> AnimationPriority {
        match self.system_load {
            load if load > 0.9 => AnimationPriority::Critical,
            load if load > 0.7 => AnimationPriority::High,
            load if load > 0.5 => AnimationPriority::Normal,
            load if load > 0.3 => AnimationPriority::Low,
            _ => AnimationPriority::VeryLow,
        }
    }

    /// 優先度に基づいてアニメーションを更新
    pub fn update_with_priority(&mut self, current_time_ms: u128, delta_time_ms: u32) -> Vec<String> {
        // 負荷が高い場合は低優先度のアニメーションをスキップ
        let threshold = self.get_priority_threshold();
        let mut completed = Vec::new();
        let mut active_count = 0;
        
        let start_time = std::time::Instant::now();
        
        // 更新間隔のスロットリングチェック
        if let Some(throttle) = self.throttle_ms {
            if current_time_ms - self.last_update_time < throttle as u128 {
                self.performance_stats.skipped_updates += 1;
                return completed;
            }
        }
        
        // 優先度に基づいてアニメーションを更新
        for (id, state) in &mut self.states {
            if state.running {
                let animation = match self.definitions.get(id) {
                    Some(anim) => anim,
                    None => continue,
                };
                
                // 優先度チェック - 閾値未満はスキップ
                if animation.priority < threshold {
                    continue;
                }
                
                active_count += 1;
                if state.update(delta_time_ms) {
                    completed.push(id.clone());
                }
            }
        }
        
        // パフォーマンス統計を更新
        let elapsed = start_time.elapsed().as_micros();
        self.update_performance_stats(active_count, elapsed);
        self.last_update_time = current_time_ms;
        
        completed
    }

    /// パフォーマンス統計情報を更新
    fn update_performance_stats(&mut self, active_count: usize, update_time_us: u128) {
        self.performance_stats.active_animations = active_count;
        self.performance_stats.last_update_time_us = update_time_us;
        
        // 平均更新時間の計算
        self.performance_stats.sample_count += 1;
        let total = self.performance_stats.avg_update_time_us * (self.performance_stats.sample_count as u128 - 1)
            + update_time_us;
        self.performance_stats.avg_update_time_us = total / self.performance_stats.sample_count as u128;
    }

    /// 非アクティブなアニメーションをクリーンアップ（オプション）
    pub fn cleanup_inactive(&mut self) {
        let inactive_ids: Vec<String> = self.states.iter()
            .filter(|(_, state)| !state.running)
            .map(|(id, _)| id.clone())
            .collect();

        for id in inactive_ids {
            self.states.remove(&id);
            // グループからも削除
            for group in self.groups.values_mut() {
                group.remove(&id);
            }
        }

        // 空のグループも削除
        let empty_groups: Vec<String> = self.groups.iter()
            .filter(|(_, members)| members.is_empty())
            .map(|(id, _)| id.clone())
            .collect();

        for group_id in empty_groups {
            self.groups.remove(&group_id);
        }
    }
}

/// アニメーション値のメモリプール
/// 同様のアニメーション値を再利用してメモリ割り当てを減らす
#[derive(Debug, Default)]
pub struct AnimationValuePool {
    /// フロート値のキャッシュ
    float_values: HashMap<String, Vec<f32>>,
    /// カラー値のキャッシュ
    color_values: HashMap<String, Vec<[f32; 4]>>,
    /// 最終アクセス時間（クリーンアップ用）
    last_access: HashMap<String, std::time::Instant>,
}

impl AnimationValuePool {
    /// 新しいプールを作成
    pub fn new() -> Self {
        Self::default()
    }
    
    /// キーに基づいてフロート値の配列を取得または計算
    pub fn get_or_compute_float_values<F>(
        &mut self, 
        key: &str,
        compute_fn: F, 
        len: usize
    ) -> &[f32] 
    where 
        F: FnOnce(usize) -> Vec<f32>
    {
        let now = std::time::Instant::now();
        self.last_access.insert(key.to_string(), now);
        
        self.float_values
            .entry(key.to_string())
            .or_insert_with(|| compute_fn(len))
            .as_slice()
    }
    
    /// キーに基づいてカラー値の配列を取得または計算
    pub fn get_or_compute_color_values<F>(
        &mut self, 
        key: &str,
        compute_fn: F, 
        len: usize
    ) -> &[[f32; 4]] 
    where 
        F: FnOnce(usize) -> Vec<[f32; 4]>
    {
        let now = std::time::Instant::now();
        self.last_access.insert(key.to_string(), now);
        
        self.color_values
            .entry(key.to_string())
            .or_insert_with(|| compute_fn(len))
            .as_slice()
    }
    
    /// 古いエントリをクリーンアップ
    pub fn cleanup(&mut self, max_age_secs: u64) {
        let now = std::time::Instant::now();
        let keys_to_remove: Vec<String> = self.last_access
            .iter()
            .filter(|(_, &time)| {
                now.duration_since(time).as_secs() > max_age_secs
            })
            .map(|(key, _)| key.clone())
            .collect();
        
        for key in &keys_to_remove {
            self.float_values.remove(key);
            self.color_values.remove(key);
            self.last_access.remove(key);
        }
    }
}

/// アニメーション値のメモリプールを使用するメソッドを追加
impl AnimationBatch {
    /// メモリプールを使用してアニメーション値を計算
    pub fn compute_values_with_pool(
        &mut self, 
        animation_id: &str, 
        property: &AnimationProperty,
        steps: usize
    ) -> Option<&[f32]> {
        let animation = self.definitions.get(animation_id)?;
        let state = self.states.get(animation_id)?;
        
        // ユニークなキャッシュキーを生成
        let cache_key = format!(
            "{}_{}_{}_{}_{}", 
            animation_id, 
            format!("{:?}", property),
            animation.duration,
            animation.easing.as_str(),
            steps
        );
        
        // 値を計算する関数
        let compute_fn = |len: usize| -> Vec<f32> {
            let mut values = Vec::with_capacity(len);
            for i in 0..len {
                let progress = i as f32 / (len - 1) as f32;
                let eased_progress = animation.easing.apply(progress);
                values.push(state.interpolate_value(property, eased_progress));
            }
            values
        };
        
        // プールから値を取得または計算
        Some(self.value_pool.get_or_compute_float_values(&cache_key, compute_fn, steps))
    }
    
    /// プールをクリーンアップ（定期的に呼び出すべき）
    pub fn cleanup_pool(&mut self, max_age_secs: u64) {
        self.value_pool.cleanup(max_age_secs);
    }
}

/// AnimationStateにアニメーション値を内挿する関数を追加
impl AnimationState {
    /// プロパティと進行度に基づいて内挿値を計算
    pub fn interpolate_value(&self, property: &AnimationProperty, progress: f32) -> f32 {
        match property {
            AnimationProperty::Opacity(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::PositionX(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::PositionY(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::ScaleX(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::ScaleY(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::Rotation(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::Width(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::Height(start, end) => {
                start + (end - start) * progress
            },
            AnimationProperty::Custom(_, start, end) => {
                start + (end - start) * progress
            },
            _ => 0.0, // Color propertiesには使用できない
        }
    }
} 