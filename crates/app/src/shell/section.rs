use gpui_kit::assets::IconName;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Section {
    Summary,
    Movements,
    Pots,
    Budget,
    Recurring,
    Debts,
    Trends,
    Settings,
}

impl Section {
    pub const ALL: [Self; 8] = [
        Self::Summary,
        Self::Movements,
        Self::Pots,
        Self::Budget,
        Self::Recurring,
        Self::Debts,
        Self::Trends,
        Self::Settings,
    ];

    pub fn key(self) -> &'static str {
        self.details().0
    }

    pub fn name(self) -> &'static str {
        self.details().1
    }

    pub fn icon(self) -> IconName {
        self.details().2
    }

    fn details(self) -> (&'static str, &'static str, IconName) {
        match self {
            Self::Summary => ("1", "Resumen", IconName::LayoutDashboard),
            Self::Movements => ("2", "Movimientos", IconName::ArrowLeftRight),
            Self::Pots => ("3", "Bolsas", IconName::PanelsTopLeft),
            Self::Budget => ("4", "Presupuesto", IconName::TextAlignStart),
            Self::Recurring => ("5", "Fijos", IconName::Calendar),
            Self::Debts => ("6", "Deudas", IconName::Users),
            Self::Trends => ("7", "Evolución", IconName::ChartLine),
            Self::Settings => ("8", "Ajustes", IconName::SlidersHorizontal),
        }
    }
}
