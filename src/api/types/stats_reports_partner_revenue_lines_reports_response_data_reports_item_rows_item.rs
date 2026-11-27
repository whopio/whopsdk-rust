pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PartnerRevenueLinesReportsResponseDataReportsItemRowsItem {
    /// Commission paid on the line's income source in the window. `null` while a day of the window is still being read. Also `null` on a line with no known income source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commission: Option<Money>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub income_source:
        Option<PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource>,
    /// `1` when the line's income source paid commission in the window, else `0`. `null` while a day of the window is still being read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paid: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revenue_line: Option<PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine>,
}

impl PartnerRevenueLinesReportsResponseDataReportsItemRowsItem {
    pub fn builder() -> PartnerRevenueLinesReportsResponseDataReportsItemRowsItemBuilder {
        <PartnerRevenueLinesReportsResponseDataReportsItemRowsItemBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PartnerRevenueLinesReportsResponseDataReportsItemRowsItemBuilder {
    commission: Option<Money>,
    income_source: Option<PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource>,
    paid: Option<i64>,
    revenue_line: Option<PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine>,
}

impl PartnerRevenueLinesReportsResponseDataReportsItemRowsItemBuilder {
    pub fn commission(mut self, value: Money) -> Self {
        self.commission = Some(value);
        self
    }

    pub fn income_source(
        mut self,
        value: PartnerRevenueLinesReportsResponseDataReportsItemRowsItemIncomeSource,
    ) -> Self {
        self.income_source = Some(value);
        self
    }

    pub fn paid(mut self, value: i64) -> Self {
        self.paid = Some(value);
        self
    }

    pub fn revenue_line(
        mut self,
        value: PartnerRevenueLinesReportsResponseDataReportsItemRowsItemRevenueLine,
    ) -> Self {
        self.revenue_line = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`PartnerRevenueLinesReportsResponseDataReportsItemRowsItem`].
    pub fn build(
        self,
    ) -> Result<PartnerRevenueLinesReportsResponseDataReportsItemRowsItem, BuildError> {
        Ok(PartnerRevenueLinesReportsResponseDataReportsItemRowsItem {
            commission: self.commission,
            income_source: self.income_source,
            paid: self.paid,
            revenue_line: self.revenue_line,
        })
    }
}
