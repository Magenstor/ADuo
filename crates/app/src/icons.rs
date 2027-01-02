use std::borrow::Cow;

use gpui_kit::{
    AssetSource, Result, SharedString,
    assets::{Assets, icon_assets},
};

icon_assets!(
    NotInTheDefaultSet,
    [
        ArrowLeftRight,
        ChartLine,
        PanelsTopLeft,
        SlidersHorizontal,
        TextAlignStart,
        Users,
    ]
);

pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match NotInTheDefaultSet.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = Assets.list(path)?;
        paths.extend(NotInTheDefaultSet.list(path)?);
        Ok(paths)
    }
}
