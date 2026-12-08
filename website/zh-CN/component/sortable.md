---
title: Sortable
description: 为短列表及分组提供受控排序、独立拖动手柄和键盘操作。
maturity: [experimental]
---

# Sortable

`Sortable` 根据应用传入的顺序显示列表，并向应用请求调整顺序。组件提供独立的拖动手柄、
拖动预览、插入指示线和键盘交互；集合、稳定 ID 和持久化均由应用管理。
`SortableItem` 将排序手柄与行内容分开，行内按钮、开关等控件仍可正常操作。

**原型范围：** 能完整显示在视口内的短垂直列表和分组。将 Sortable 放入分组内容中，
即可分别调整整组顺序和组内条目顺序。通过 `can_move` 设置应用的目标位置规则。
目前不支持跨列表转移、边缘自动滚动或虚拟化。此原型不包含在 GPUI Kit 0.13.0 发布版中。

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

## 分组与嵌套列表

将分组表示为外层的 `SortableItem`，并在它的内容中放入内层 `Sortable`。
外层回调移动完整的分组值及其子条目；每个内层回调只在自己的组内查找请求中的 ID。
层级模型由应用持有，组件不另设分组状态对象。

对于包含 `id`、`label` 和 `items` 字段的分组，可在视图的 render 中这样组合：

```rust
Sortable::new("groups")
    .items(self.groups.iter().map(|group| {
        let group_id = group.id.clone();
        SortableItem::new(group_id.clone())
            .accessibility_label(group.label.clone())
            .child(
                Sortable::new("rows")
                    .items(group.items.iter().map(|(id, label)| {
                        SortableItem::new(id.clone())
                            .accessibility_label(label.clone())
                            .child(label.clone())
                    }))
                    .on_reorder(cx.listener(move |this, movement, window, cx| {
                        this.request_item_reorder(&group_id, movement, window, cx);
                    })),
            )
    }))
    .on_reorder(cx.listener(Self::request_group_reorder))
```

这两个应用方法沿用前面的基于 ID 的移动方式：
`request_group_reorder` 查找分组集合；
`request_item_reorder` 先查找 `group_id`，再查找该组中的条目。
移动整组时，子条目及其状态随组保留。Story 展示了这种组合，行内开关和按钮均可操作。

拖动整组经过嵌套行或控件时，仍然调整外层分组顺序。拖动子条目时，操作始终局限于发起拖动的
内层列表；在另一组上松开不会请求转移。即使局部条目 ID 相同，各容器也不会消费对方的拖动。
键盘排序同样只作用于当前焦点手柄所在的列表。

请将此组合用于有界内容。它不提供树节点重新挂载、跨组转移、独立滚动协调或虚拟化。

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
| 排序时按 Up / Down | 移动到下一个允许的位置 |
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
通过 `can_move` 限制固定位置或其他目标位置规则，并在持有集合的一方验证请求。

## 允许的移动

`Sortable::can_move` 接收只读条件回调：

```rust
Fn(&SortableMove, &App) -> bool + 'static
```

未设置条件时，源容器内其他有效的移动均可执行。条件回调不能允许跨列表转移，也不能绕过
源条目禁用、重复 ID 或无变化移动的限制。

同一条规则用于指针插入指示线、键盘候选位置和最终提交。Up 和 Down 会跳过不允许的位置；
如果该方向已没有可用位置，候选位置保持不变。指针停在不允许的位置时，不显示插入指示线，
也不会调用 `on_reorder`。

条件回调应无副作用：渲染或处理输入时可能多次调用它。可以通过 `&App` 读取当前应用状态。
状态改变后，应通知持有视图的一方刷新反馈；执行请求前仍应依据当前模型验证。

例如，下面的规则可让原本位于首位的 `desktop` 条目保持在列表开头：

```rust
fn desktop_first(movement: &SortableMove) -> bool {
    movement.item() != &ElementId::from("desktop")
        && (movement.target() != &ElementId::from("desktop")
            || movement.placement() == SortablePlacement::After)
}
```

在 Sortable builder 中添加 `.can_move(|movement, _| desktop_first(movement))`，
并在应用回调中使用同一条规则。同时在 `desktop` 条目上设置 `.disabled(true)`，
让手柄明确显示该条目不可移动。仅禁用手柄仍会允许其他条目移动到它之前。
条件回调限制目标位置，不会自动禁用源条目的手柄。

## API

| API | 约定 |
| --- | --- |
| `Sortable::new(id)` | 创建具有稳定身份的垂直容器 |
| `.item(item)` / `.items(items)` | 传入当前有序的 `SortableItem` 集合 |
| `.disabled(bool)` | 设置排序是否禁用；默认为 `false` |
| `.can_move(predicate)` | 用 `Fn(&SortableMove, &App) -> bool` 限制目标位置；默认允许有效移动 |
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

**Grouped channels** 部分包含 Personal 和 Team 两个分组，每组都有可操作的 Enabled
开关和 Inspect 按钮。外层手柄移动整组，内层手柄在组内调整 Email digest 和 Mobile push
的顺序。Desktop alerts 通过禁用源手柄及 `can_move` 规则保持首位。
关闭 **Apply grouped moves** 可忽略这两类请求；**Reset groups** 恢复示例。
分组和子条目的当前顺序始终可见。

这些示例展示短列表和分组。大集合及边缘自动滚动仍不受支持。
Windows/macOS 原生渲染、无障碍 Press 分发和屏幕阅读器播报需要单独进行平台验证。
