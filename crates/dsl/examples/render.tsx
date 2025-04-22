/**
 * Example Hokusai render.tsx file
 * This file defines the rendering pipelines, A-Frame scene, and UI elements
 */

{/* Tailwind CSS styles */}
<style>
.overlay {
  @apply fixed top-0 left-0 w-full h-full pointer-events-none;
}

.debug-panel {
  @apply absolute top-4 right-4 bg-gray-800/80 text-white p-4 rounded shadow-lg;
  @apply pointer-events-auto;
}

.fps-counter {
  @apply text-xl font-mono;
}

.info-text {
  @apply text-sm opacity-70;
}
</style>

{/* Pipeline definitions */}
<Pipeline name="standardMaterial" format="bgra8unorm-srgb">
  {/* Vertex shader */}
  <VertexShader entry="vs_main">
    {`
    struct VertexInput {
      @location(0) position: vec3<f32>,
      @location(1) normal: vec3<f32>,
      @location(2) uv: vec2<f32>,
    };
    
    struct VertexOutput {
      @builtin(position) position: vec4<f32>,
      @location(0) normal: vec3<f32>,
      @location(1) uv: vec2<f32>,
    };
    
    @group(0) @binding(0)
    var<uniform> modelViewProj: mat4x4<f32>;
    
    @vertex
    fn vs_main(in: VertexInput) -> VertexOutput {
      var out: VertexOutput;
      out.position = modelViewProj * vec4<f32>(in.position, 1.0);
      out.normal = in.normal;
      out.uv = in.uv;
      return out;
    }
    `}
  </VertexShader>
  
  {/* Fragment shader */}
  <FragmentShader entry="fs_main">
    {`
    struct VertexOutput {
      @builtin(position) position: vec4<f32>,
      @location(0) normal: vec3<f32>,
      @location(1) uv: vec2<f32>,
    };
    
    @group(0) @binding(1)
    var baseColorTexture: texture_2d<f32>;
    @group(0) @binding(2)
    var baseColorSampler: sampler;
    
    @fragment
    fn fs_main(in: VertexOutput) -> @location(0) vec4<f32> {
      let baseColor = textureSample(baseColorTexture, baseColorSampler, in.uv);
      let lightDir = normalize(vec3<f32>(1.0, 1.0, 1.0));
      let diffuse = max(dot(in.normal, lightDir), 0.1);
      
      return vec4<f32>(baseColor.rgb * diffuse, baseColor.a);
    }
    `}
  </FragmentShader>
  
  {/* Render passes */}
  <Pass name="forward" colorTargets={["main"]}>
    <DepthStencil format="depth32float" depthWriteEnabled={true} depthCompare="less" />
    <VertexBuffer name="position" format="float32x3" />
    <VertexBuffer name="normal" format="float32x3" />
    <VertexBuffer name="uv" format="float32x2" />
    <BindGroup slot={0}>
      <Uniform name="modelViewProj" type="mat4x4<f32>" />
      <Texture name="baseColorTexture" type="texture_2d<f32>" />
      <Sampler name="baseColorSampler" />
    </BindGroup>
  </Pass>
</Pipeline>

{/* A-Frame scene definition */}
<a-scene>
  <a-assets>
    <img id="sky" src="textures/sky.jpg" />
    <img id="grass" src="textures/grass.jpg" />
    <img id="crate" src="textures/crate.jpg" />
  </a-assets>
  
  {/* Environment */}
  <a-sky src="#sky" />
  <a-plane position="0 0 0" rotation="-90 0 0" width="30" height="30" src="#grass" repeat="10 10" />
  
  {/* Objects */}
  <a-box position="-1 0.5 -3" rotation="0 45 0" src="#crate" shadow />
  <a-sphere position="0 1.25 -5" radius="1.25" color="#EF2D5E" shadow />
  <a-cylinder position="1 0.75 -3" radius="0.5" height="1.5" color="#FFC65D" shadow />
  
  {/* Lighting */}
  <a-light type="ambient" color="#445451" intensity="0.5" />
  <a-light type="directional" color="#FFFFFF" intensity="0.8" position="-1 1 1" cast-shadow />
</a-scene>

{/* UI Overlay */}
<UI>
  <div className="overlay">
    <div className="debug-panel">
      <div className="fps-counter">FPS: <span id="fps">60</span></div>
      <div className="info-text">Hokusai Engine Demo</div>
    </div>
  </div>
</UI> 