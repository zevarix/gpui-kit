---
title: Sortable
description: 为短垂直列表提供受控排序、独立拖动手柄和键盘操作。
maturity: [experimental]
---

# Sortable

`Sortable` 根据应用传入的顺序显示列表，并向应用请求调整顺序。组件提供独立的拖动手柄、
拖动预览、插入指示线和键盘交互；集合、稳定 ID 和持久化均由应用管理。
`SortableItem` 将排序手柄与行内容分开，行内按钮、开关等控件仍可正常操作。

**原型范围：** 能完整显示在视口内的短垂直列表。目前不支持嵌套 Sortable、跨列表转移、
边缘自动滚动、虚拟化或应用自定义的移动条件。此原型不包含在 GPUI Kit 0.13.0 发布版中。

## 导入

```rust
use gpui_kit::component::sortable::{
    Sortable, SortableItem, SortableMove, SortablePlacement,
};
```

与其他样式组件一样，打开窗口前须调用 `gpui_kit::init(cx)`。
Sortable 使用手柄 Button 原有的激活行为。

## 受控排序

按当前顺序传入条目。提交有效移动时，`on_reorder` 只调用一次，参数包含待移动条目的 ID、
目标条目的 ID，以及 `Before` 或 `After`。应用应在当前集合中查找这两个 ID，
确认允许移动后更新集合，再调用 `cx.notify()`。

下面的完整视图展示了这种状态归属：

```rust
use gpui_kit::{Context, ElementId, IntoElement, Render, SharedString, Window, prelude::*};
use gpui_kit::component::sortable::{
    Sortable, SortableItem, SortableMove, SortablePlacement,
};

struct ChannelOrder {
    items: Vec<(ElementId, SharedString)>,
}

impl Default for ChannelOrder {
    fn default() -> Self {
        Self {
            items: [
                ("desktop", "桌面提醒"),
                ("email", "邮件摘要"),
                ("mobile", "移动推送"),
            ]
            .into_iter()
            .map(|(id, label)| (id.into(), label.into()))
            .collect(),
        }
    }
}

impl ChannelOrder {
    fn request_reorder(
        &mut self,
        movement: &SortableMove,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let source = self.items.iter().position(|(id, _)| id == movement.item());
        let target = self.items.iter().position(|(id, _)| id == movement.target());
        let (Some(source), Some(target)) = (source, target) else {
            return;
        };
        if source == target {
            return;
        }

        let gap = target + usize::from(movement.placement() == SortablePlacement::After);
        let insertion = gap - usize::from(source < gap);
        let item = self.items.remove(source);
        self.items.insert(insertion, item);
        cx.notify();
    }
}

impl Render for ChannelOrder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Sortable::new("channel-order")
            .w_full()
            .items(self.items.iter().map(|(id, label)| {
                SortableItem::new(id.clone())
                    .accessibility_label(label.clone())
                    .child(label.clone())
            }))
            .on_reorder(cx.listener(Self::request_reorder))
    }
}
```

组件会先清除待提交的交互状态，再调用回调，因此回调可以同步更新或移除视图。
如果应用忽略请求，传入的顺序保持不变，当前交互仍会结束。
组件没有持有集合的 `SortableState`，也不会自动保存。

没有 `on_reorder` 的容器不可排序，其手柄不会提供可用的排序操作。
只有应用能够处理移动请求时，才应注册回调。

## 身份与动态更新

容器 ID 应保持稳定，条目 ID 在容器内必须唯一。使用业务对象的 ID，不要使用行索引或
翻译后的标签。修改标签不应改变条目身份。并列的独立容器可以复用局部条目 ID；
拖动始终属于发起操作的容器。

外部更新传入的 ID 顺序会取消进行中的交互。移除源条目或目标条目、修改条目的禁用状态、
禁用容器或移除回调也会取消交互。出现重复 ID 时，列表不可排序，不会任意选择其中一行。
应用在执行请求前，仍应根据当前模型重新查找 ID。

## 指针操作

从独立的手柄开始拖动。行内按钮、开关和其他控件保留原有的指针及键盘行为。
只有手柄会启动拖动；预览显示条目名称，不会复制整行的交互控件。
单击手柄也可开始排序：使用 Up 或 Down 选择位置，再次单击手柄即可提交。

指针位于目标行的上半部分时，表示插入到该行之前；位于下半部分时，表示插入到该行之后。
相邻行边缘对应同一个插入位置，因此只显示一条指示线。不会改变顺序的位置不产生移动请求。
悬停只更新候选位置，不修改应用持有的顺序。

在有效位置松开指针会请求移动。按 Escape 或在列表外松开会取消交互。
取消或忽略移动后，插入指示线会消失，下一次交互可正常开始。

## 键盘与无障碍

每个手柄都是语义上的 Button，无障碍名称为 `Reorder {item label}`。
即使行内容较复杂，也应通过 `accessibility_label` 提供有意义的条目名称。未设置时使用默认名称 `Item`。
组件使用身份稳定的 LiveRegion 播报排序状态，不会为了播报而转移无障碍焦点。

| 输入 | 结果 |
| --- | --- |
| Tab / Shift-Tab | 按正常顺序在控件间导航 |
| 单击手柄、原生 Press，或在手柄上按 Space / Enter | 开始排序，或提交当前候选位置 |
| 排序时按 Up / Down | 将候选位置移动一位 |
| Escape | 取消，不产生移动请求 |
| 排序时按 Tab / Shift-Tab | 先取消排序，再继续正常导航 |

候选位置不会越过首尾边界，也不会循环。提交未改变的位置不会调用 `on_reorder`。
应用接受移动后，键盘焦点仍跟随同一条目的手柄。如果活动条目消失，焦点会转移到仍可用的
条目手柄或所在列表。

原生无障碍 Press 使用同一个开始／提交操作。Button 的语义和 LiveRegion 提供相应的
无障碍接入；实际屏幕阅读器播报及原生操作分发仍取决于平台适配层。

行不会被当作列表框选项，排序也不会建立选择模型。行内控件保留各自的角色、标签和 Tab 停靠点。

## 禁用行为

`Sortable::disabled(true)` 禁用整个列表的排序操作。
`SortableItem::disabled(true)` 阻止该条目发起移动。这两项设置都不会禁用应用提供的行内控件。

禁用条目**并不固定其位置**：其他条目仍可移动到它的前后，改变它在列表中的序号。
如果应用需要固定位置或其他业务规则，应在持有集合的一方验证请求。
此原型尚未提供同时限制预览目标的条件回调。

## API

| API | 约定 |
| --- | --- |
| `Sortable::new(id)` | 创建具有稳定身份的垂直容器 |
| `.item(item)` / `.items(items)` | 传入当前有序的 `SortableItem` 集合 |
| `.disabled(bool)` | 设置排序是否禁用；默认为 `false` |
| `.on_reorder(callback)` | 接收 `Fn(&SortableMove, &mut Window, &mut App)` 请求 |
| `SortableItem::new(id)` | 创建具有稳定身份的行 |
| `.accessibility_label(label)` | 为手柄、预览和播报提供条目名称 |
| `.child(content)` / `.children(content)` | 组合由应用提供的行内容 |
| `.disabled(bool)` | 阻止该条目发起排序 |
| `SortableMove::item()` | 读取待移动条目的 `&ElementId` |
| `SortableMove::target()` | 读取目标条目的 `&ElementId` |
| `SortableMove::placement()` | 读取 `SortablePlacement::Before` 或 `After` |

`Sortable` 实现了 `Styled`，可用于调整容器外观。应用的间距和字号应使用相对尺度，
颜色来自当前主题。组件负责手柄区域和插入反馈。

## Gallery

Sortable story 展示四行通知渠道，每行的 Enabled 开关和 Inspect 按钮均可操作。
关闭 **Apply moves** 可以观察请求被忽略而顺序保持不变的行为。
**Enable reordering** 和 **Allow moving Mobile push** 分别展示容器和单条目的可用状态。
**Reverse order** 直接修改应用模型，**Reset example** 恢复初始示例。
当前顺序以及最近一次被应用或忽略的请求始终可见。

此 story 只展示有界原型，不表示嵌套设置分组、大集合或祖先滚动行为已经通过验证。
