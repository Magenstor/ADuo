use gpui_kit::{
    AnyElement, ElementId, ParentElement as _, SharedString, Styled as _,
    component::{
        StyledExt as _,
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
    },
    prelude::FluentBuilder as _,
};

use crate::TextStyles as _;

/// A column of a [`table`]: words start on the left and amounts end on the right.
#[derive(Clone)]
pub struct Column {
    title: SharedString,
    is_amount: bool,
}

impl Column {
    pub fn text(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            is_amount: false,
        }
    }

    pub fn amount(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            is_amount: true,
        }
    }
}

/// Compares a few things. It draws every row, so a long set needs a virtual list instead.
pub fn table(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    columns: &[Column],
    rows: impl IntoIterator<Item = Vec<AnyElement>>,
) -> Table {
    let head = columns.iter().map(|column| {
        TableHead::new()
            .px_0()
            .when(column.is_amount, |head| head.text_right())
            .child(column.title.clone())
    });
    let body = rows.into_iter().map(|cells| {
        TableRow::new().children(cells.into_iter().zip(columns).map(|(cell, column)| {
            TableCell::new()
                .px_0()
                .py_3()
                .when(column.is_amount, |cell| {
                    cell.text_right().font_medium().tabular()
                })
                .child(cell)
        }))
    });
    Table::new()
        .id(id)
        .accessibility_label(label)
        .text_body()
        .child(
            TableHeader::new()
                .text_note()
                .child(TableRow::new().children(head)),
        )
        .child(TableBody::new().children(body))
}
