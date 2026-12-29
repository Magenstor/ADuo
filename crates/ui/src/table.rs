use gpui_kit::{
    AnyElement, ElementId, ParentElement as _, SharedString, Styled as _,
    component::{
        StyledExt as _,
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
    },
    prelude::FluentBuilder as _,
};

use crate::TextStyles as _;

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
                    cell.text_right().font_medium().equal_width_digits()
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
