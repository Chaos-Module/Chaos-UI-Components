# Chaos-UI-Components

Chaos 原生模块共用的 UI 组件库。卡片、设置行、按钮、开关、文字都在这里，模块
不要自己再拼一遍 LVGL。

## 边界

- 组件库**不含固件地址**。所有绘制经过调用方传入的 `Backend`（一张函数指针表），
  由 Core 用目标固件的绑定实现。这样同一份组件代码可以在不同固件上跑。
- 视觉参数（圆角 36、卡片色 #262626、字号 28/30/32）量自 `design/Chaos` 的设计
  稿，和当前主页的图片版本保持同一套数值，避免以后做业务页时又对不上。
- 不依赖 `std`，不用堆分配；每个组件只返回句柄，生命周期归父对象。

## 为什么不是 Lua

设备端表盘 Lua 只能跑单入口脚本，没有可靠的模块加载通道；而业务模块是原生
KO，界面就应该是原生对象。组件库服务的是后者。

## 控件

| 组件 | 对应设计稿 |
|---|---|
| `Label` | 卡片标题、副标题、时钟 |
| `Card` | 主页 CPU / 内存 / 存储卡片，以及所有 `#262626` 圆角块 |
| `Row` | 设置页「注入到设置」这类整行可点的条目 |
| `Button` | 主按钮（蓝）、次按钮（卡片色）、危险按钮（红） |
| `Switch` | 设置页 78×50 胶囊开关 |
| `PageHeader`（运行时覆盖层） | 主页 Back_B：x6/y6，72×72；时钟 MiSans24，y7、白色60% |
| `CardReadout`（运行时覆盖层） | 主页数值 MiSans28、白色60%；内存/存储条284×13 |

2026-12-04 已通过 Figma+EX 只读检查 [主页设计](https://figma.com/design/cZNPeF8Yc7roQqrffOHXr7/Chaos-Module?node-id=2-3)、Back_B（2:10）、时钟（2:5）、统计容器（7:689）、内存值（2:16）和条（2:224）。设计静态层仍使用已有图片；`OverlayBackend` 只提供本次实际需要的文字、命中区、进度条。主页必须调用这些组件，不能把底图中的返回箭头当交互控件。组件不拥有 timer，父页销毁即释放其 LVGL 对象；调用者负责停止刷新。

`Backend` 的通用 Card/Button/Row 等属于源码组件，目前没有完整目标驱动与逐控件真机验收；不能仅凭本库存在就称其已经被页面使用。

## 使用

```rust
use chaos_ui::{Backend, Theme, CardSpec, card, card_title};

let b = Backend { /* Core 提供的函数指针 */ };
let c = card(&b, page, CardSpec { x: 6, y: 84, w: 324, h: 112 });
card_title(&b, c, b"\xE6\x94\xAF\xE6\x8C\x81\xE6\x9C\xBA\xE5\x9E\x8B\0");
```

所有组件构造时会清零 `outline / border / shadow`：默认主题给对象挂的阴影，在
深色界面上就是每个字下面那层灰影。
