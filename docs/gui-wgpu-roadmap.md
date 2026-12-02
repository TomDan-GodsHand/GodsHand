# GodsHand GUI (`winit` + `wgpu`) 渲染搭建 Roadmap

## 整体分层架构

`ECS` 负责纯逻辑仿真（稳定 60Hz），`gui` 负责窗口事件与 GPU 渲染（随显示器刷新率独立运行），两者完全解耦：

```text
crates/gui (App = winit 窗口 + wgpu 渲染器 + EcsCore)
  ├── 窗口缩放事件     ──> renderer.resize(width, height)
  ├── 累加器满 1/60s   ──> ecs.update(1.0 / 60.0)      # 纯 ECS 稳定逻辑帧（PhysicsSystem 等）
  └── 每次屏幕重绘     ──> renderer.render(&instances) # 纯 wgpu 只读 ECS Transform 画画面
```

推荐 `crates/gui/src/` 文件结构：

```text
crates/gui/src/
├── main.rs        # winit ApplicationHandler + 固定步长累加器 + EcsCore 组装
├── renderer.rs    # WgpuRenderer（Surface / Device / Queue / Pipeline / 深度缓冲 / Instancing）
├── camera.rs      # 3D 透视相机（View * Projection 矩阵与 Uniform）
└── shader.wgsl    # WGSL 顶点 + 片元着色器
```

---

## Phase 0：依赖与基础准备

- [x] 安装 `crates/gui` 所需 5 个依赖：
  ```powershell
  cargo add winit wgpu pollster glam -p godshand-gui
  cargo add bytemuck -F derive -p godshand-gui
  ```
- [x] 在 `crates/gui/src/` 下先建好空模块文件并挂进 `main.rs`：
  - `renderer.rs`
  - `camera.rs`
  - `shader.wgsl`
- [x] **验收**：`cargo check -p godshand-gui` 正常通过。

---

## Phase 1：`winit` 空白窗口与事件循环

- [ ] 定义 `App` 结构体，持有 `window: Option<Arc<Window>>`（必须用 `Arc<Window>`，方便下一步给 `wgpu::Surface<'static>` 共享所有权）。
- [ ] 为 `App` 实现 `winit::application::ApplicationHandler`：
  - [ ] 在 `resumed()` 中创建窗口（标题如 `"GodsHand"`，初始尺寸如 `1280x720`）并保存到 `self.window`。
  - [ ] 在 `window_event()` 中处理 `WindowEvent::CloseRequested` 调用 `event_loop.exit()`。
  - [ ] 在 `window_event()` 中处理 `WindowEvent::RedrawRequested`，并在末尾调用 `window.request_redraw()` 持续驱动帧循环。
- [ ] 在 `main()` 中创建 `EventLoop::new()` 并调用 `event_loop.run_app(&mut app)`。
- [ ] **验收**：`cargo run -p godshand-gui` 弹出窗口，点击右上角关闭按钮能正常退出。

---

## Phase 2：接入 `wgpu` 清屏上色与 Resize

- [ ] 在 `renderer.rs` 中定义 `WgpuRenderer`，包含：
  - `surface: wgpu::Surface<'static>`
  - `device: wgpu::Device`
  - `queue: wgpu::Queue`
  - `config: wgpu::SurfaceConfiguration`
  - `size: winit::dpi::PhysicalSize<u32>`
- [ ] 实现 `WgpuRenderer::new(window: Arc<Window>) -> Self`（内部用 `pollster::block_on` 同步等待异步调用）：
  - [ ] 创建 `wgpu::Instance` 和 `surface`（`instance.create_surface(window)`）。
  - [ ] 请求 `Adapter` 与 `(Device, Queue)`。
  - [ ] 根据 `surface.get_capabilities(&adapter)` 构建 `SurfaceConfiguration` 并调用 `surface.configure(&device, &config)`。
- [ ] 实现 `resize(&mut self, width: u32, height: u32)`：
  - [ ] **关键避坑**：当 `width == 0 || height == 0`（窗口最小化）时直接 `return`，防止 `wgpu` panic。
  - [ ] 更新 `config.width` / `config.height` 并重新 `surface.configure`。
- [ ] 实现 `render(&mut self)`：
  - [ ] 获取 `surface.get_current_texture()`（处理 `Lost` / `Outdated` 时重建 surface）。
  - [ ] 创建 `CommandEncoder` 和 `RenderPass`，设置 `LoadOp::Clear(wgpu::Color { r: 0.1, g: 0.2, b: 0.3, a: 1.0 })`。
  - [ ] `queue.submit(...)` 并 `output.present()`。
- [ ] 在 `App` 中挂接 `WgpuRenderer`，将 `WindowEvent::Resized` 转发给 `renderer.resize(...)`，在 `RedrawRequested` 中调用 `renderer.render()`。
- [ ] **验收**：窗口显示纯蓝背景；拖动缩放窗口、最小化再恢复均不崩溃。

---

## Phase 3：渲染单个 3D 立方体（管线 + 相机 + 深度缓冲）

- [ ] 定义立方体顶点与索引数据：
  - [ ] 定义 `#[repr(C)] #[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)] struct Vertex { position: [f32; 3] }`（或附带法线 `normal: [f32; 3]` 做简单光照）。
  - [ ] 准备立方体顶点数组与 36 个三角形索引（12 个面三角形），创建 `VertexBuffer` 和 `IndexBuffer`。
- [ ] 实现 `camera.rs`（3D 透视相机）：
  - [ ] 使用 `glam::Mat4::look_at_rh` 和 `glam::Mat4::perspective_rh` 计算 `view_proj` 矩阵。
  - [ ] 定义 `#[repr(C)] #[derive(Copy, Clone, Pod, Zeroable)] struct CameraUniform { view_proj: [[f32; 4]; 4] }`。
  - [ ] 创建相机 `UniformBuffer`、`BindGroupLayout` 和 `BindGroup`；在 `resize` 时同步更新宽高比（`aspect = width as f32 / height as f32`）并 `queue.write_buffer`。
- [ ] 创建深度缓冲（Depth Texture）：
  - [ ] 创建 `TextureFormat::Depth32Float` 贴图及其 `TextureView`。
  - [ ] **关键避坑**：在 `resize()` 时必须同步重建深度贴图，尺寸要和窗口完全一致。
  - [ ] 在 `RenderPipeline` 中开启 `DepthStencilState`（`CompareFunction::Less`，开启深度写入）。
- [ ] 编写 `shader.wgsl`：
  - [ ] 顶点着色器读取 `@group(0) @binding(0)` 的 `camera.view_proj`，输出 `camera.view_proj * vec4<f32>(in.position, 1.0)`。
  - [ ] 片元着色器输出固定测试颜色（如橙色 `vec4<f32>(1.0, 0.5, 0.2, 1.0)`）。
- [ ] 创建 `RenderPipeline` 并在 `render()` 中绑定管线、相机 `BindGroup`、顶点/索引缓冲并调用 `draw_indexed(0..36, 0, 0..1)`。
- [ ] **验收**：窗口中央正常显示一个立体感正确的 3D 立方体（前后遮挡关系正确）。

---

## Phase 4：Instancing 实例化绘制（1 次 DrawCall 画 1024 个彩色方块）

- [ ] 定义实例数据结构（`#[repr(C)] #[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]`）：
  ```rust
  pub struct InstanceRaw {
      pub model: [[f32; 4]; 4], // 单个实体的缩放 + 旋转 + 平移矩阵
      pub color: [f32; 4],      // RGBA 颜色
  }
  ```
- [ ] 在 `renderer.rs` 中预分配 `InstanceBuffer`（容量如 `1024` 个 `InstanceRaw`，用途为 `VERTEX | COPY_DST`）。
- [ ] 为 `RenderPipeline` 添加第 2 个 `VertexBufferLayout`（`step_mode: VertexStepMode::Instance`，占用 `shader_location` 例如 `1..=4` 存 `mat4x4` 的 4 列，`5` 存 `color`）。
- [ ] 更新 `shader.wgsl`：
  - [ ] 顶点着色器用 `model_matrix * vec4<f32>(in.position, 1.0)` 变换到世界坐标，再乘 `camera.view_proj`。
  - [ ] 将实例的 `color` 传给片元着色器输出。
- [ ] 修改 `renderer.render(&mut self, instances: &[InstanceRaw])`：
  - [ ] 若 `instances` 非空，用 `queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(instances))` 上传。
  - [ ] 绑定第 1 号顶点缓冲为 `instance_buffer`，调用 `draw_indexed(0..36, 0, 0..instances.len() as u32)`。
- [ ] **验收**：用假数据构造 100 个不同位置与颜色的 `InstanceRaw`，一帧画出满屏彩色 3D 立方体。

---

## Phase 5：接入 `EcsCore` 与固定步长解耦循环

### 5.1 `crates/ecs` 两处小优化
- [ ] 将 `EcsCore::get_component` 的 `&mut self` 改为只读 `&self`（方便渲染器只读查询组件）。
- [ ] 在 `SystemManager` 中增加 `order: Vec<TypeId>`，保证 `update_all` 严格按注册顺序执行系统（避免 `HashMap` 随机顺序）。

### 5.2 在 `crates/gui` 中合体
- [ ] 在 `gui` 里给每个实体增加 `Color([f32; 4])` 组件（并注册到 `EcsCore`）。
- [ ] 把 `Vec3` 统一替换成 `glam::Vec3`（或提供转换方法），方便用 `glam::Mat4::from_scale_rotation_translation(...)` 生成模型矩阵。
- [ ] 将 `EcsCore`、`entities: Vec<Entity>`、累加器字段放进 `App`：
  - `const FIXED_DT: f32 = 1.0 / 60.0;`
  - `const MAX_FRAME_TIME: f32 = 0.25;`
  - `accumulator: f32`
  - `last_time: Instant`
- [ ] 在 `RedrawRequested` 中运行解耦主循环：
  - [ ] 计算 `frame_time = (now - last_time).as_secs_f32().min(MAX_FRAME_TIME)` 并累加到 `accumulator`。
  - [ ] `while self.accumulator >= FIXED_DT { self.ecs.update(FIXED_DT).unwrap(); self.accumulator -= FIXED_DT; }`
  - [ ] 遍历 `self.entities`，读取 `Transform` 与 `Color` 填充复用缓冲区 `self.instances: Vec<InstanceRaw>`。
  - [ ] 调用 `renderer.render(&self.instances)`。
- [ ] **验收**：弹出窗口中 1024 个彩色 3D 方块在重力下以稳定 60Hz 丝滑下落，渲染帧率与逻辑帧率完全解耦。

---

## Phase 6：进阶打磨（按需自选）

- [ ] **性能提速**：给 `ComponentArray<T>` 补回 `entity_to_index: HashMap<Entity, usize>`（或 Sparse Set），把查找从 $O(N)$ 降到 $O(1)$，轻松撑起上万实体。
- [ ] **简单光照**：给立方体顶点加上法线 `normal`，在 `shader.wgsl` 里加一行方向光点积 `max(dot(normal, light_dir), 0.2)`，3D 立体感瞬间拉满。
- [ ] **相机漫游**：监听 `winit` 键盘 WASD / 鼠标拖动移动相机观察视角。
- [ ] **高刷插值**：实体记录 `prev_position`，渲染时用 `alpha = accumulator / FIXED_DT` 做 `prev_pos.lerp(pos, alpha)`，在 144Hz/240Hz 显示器上更顺滑。
- [ ] **帧率显示**：每秒统计一次渲染 FPS 和物理 TPS，更新到窗口标题栏（`window.set_title(...)`）。
