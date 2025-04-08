// シェーダーエフェクト - テクスチャにエフェクトを適用する

struct VertexInput {
    @location(0) position: vec3<f32>,
    @location(1) tex_coords: vec2<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) tex_coords: vec2<f32>,
};

// 効果のパラメータ
struct EffectParams {
    @location(0) effect_type: u32,
    @location(1) intensity: f32,
    @location(2) time: f32,
}

@vertex
fn vs_main(
    model: VertexInput,
) -> VertexOutput {
    var out: VertexOutput;
    out.tex_coords = model.tex_coords;
    out.clip_position = vec4<f32>(model.position, 1.0);
    return out;
}

// フラグメントシェーダー - 複数のエフェクトをサポート
@group(0) @binding(0)
var t_diffuse: texture_2d<f32>;

@group(0) @binding(1)
var s_diffuse: sampler;

@group(1) @binding(0)
var<uniform> params: EffectParams;

@fragment
fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
    var tex_coords = in.tex_coords;
    var color = textureSample(t_diffuse, s_diffuse, tex_coords);
    
    // エフェクトのタイプによって異なる処理を行う
    switch(params.effect_type) {
        // グレースケール
        case 1u: {
            let gray = dot(color.rgb, vec3<f32>(0.299, 0.587, 0.114));
            let factor = 1.0 - params.intensity;
            color = vec4<f32>(
                color.r * factor + gray * params.intensity,
                color.g * factor + gray * params.intensity,
                color.b * factor + gray * params.intensity,
                color.a
            );
        }
        // セピア
        case 2u: {
            let gray = dot(color.rgb, vec3<f32>(0.299, 0.587, 0.114));
            let sepiaR = gray * 1.08;
            let sepiaG = gray * 0.82;
            let sepiaB = gray * 0.53;
            color = vec4<f32>(
                color.r * (1.0 - params.intensity) + sepiaR * params.intensity,
                color.g * (1.0 - params.intensity) + sepiaG * params.intensity,
                color.b * (1.0 - params.intensity) + sepiaB * params.intensity,
                color.a
            );
        }
        // 波紋効果
        case 3u: {
            let center = vec2<f32>(0.5, 0.5);
            let dist = distance(tex_coords, center);
            let freq = 20.0 * params.intensity;
            let time_factor = params.time * 2.0;
            let offset = sin(dist * freq - time_factor) * 0.01 * params.intensity;
            
            let dir = normalize(tex_coords - center);
            let distorted_coords = tex_coords + dir * offset;
            
            // サンプリング範囲を制限
            if (distorted_coords.x >= 0.0 && distorted_coords.x <= 1.0 && 
                distorted_coords.y >= 0.0 && distorted_coords.y <= 1.0) {
                color = textureSample(t_diffuse, s_diffuse, distorted_coords);
            }
        }
        // 色反転
        case 4u: {
            color = vec4<f32>(
                (1.0 - color.r) * params.intensity + color.r * (1.0 - params.intensity),
                (1.0 - color.g) * params.intensity + color.g * (1.0 - params.intensity),
                (1.0 - color.b) * params.intensity + color.b * (1.0 - params.intensity),
                color.a
            );
        }
        // 彩度調整
        case 5u: {
            let gray = dot(color.rgb, vec3<f32>(0.299, 0.587, 0.114));
            let factor = params.intensity * 2.0; // 0.0~2.0の範囲に
            color = vec4<f32>(
                gray + (color.r - gray) * factor,
                gray + (color.g - gray) * factor,
                gray + (color.b - gray) * factor,
                color.a
            );
        }
        default: {} // 何もしない
    }
    
    return color;
} 