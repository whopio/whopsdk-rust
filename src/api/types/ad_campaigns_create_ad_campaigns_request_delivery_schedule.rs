pub use crate::prelude::*;

/// Hours the campaign runs in each week, keyed by day, in the account's scheduling time zone. Each window runs from `start` to `end` on the hour, with `24:00` for midnight. A day's windows can't overlap or touch. A day that's empty or left out doesn't run. The schedule is replaced as a whole. `null` runs at every hour. Only for campaigns that own the budget. Setting one removes the schedules its ad groups set for themselves.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct CreateAdCampaignsRequestDeliverySchedule {
    /// Windows the campaign runs in on Friday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleFridayItem>>,
    /// Windows the campaign runs in on Monday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleMondayItem>>,
    /// Windows the campaign runs in on Saturday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saturday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleSaturdayItem>>,
    /// Windows the campaign runs in on Sunday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sunday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleSundayItem>>,
    /// Windows the campaign runs in on Thursday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thursday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleThursdayItem>>,
    /// Windows the campaign runs in on Tuesday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tuesday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleTuesdayItem>>,
    /// Windows the campaign runs in on Wednesday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wednesday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleWednesdayItem>>,
}

impl CreateAdCampaignsRequestDeliverySchedule {
    pub fn builder() -> CreateAdCampaignsRequestDeliveryScheduleBuilder {
        <CreateAdCampaignsRequestDeliveryScheduleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CreateAdCampaignsRequestDeliveryScheduleBuilder {
    friday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleFridayItem>>,
    monday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleMondayItem>>,
    saturday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleSaturdayItem>>,
    sunday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleSundayItem>>,
    thursday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleThursdayItem>>,
    tuesday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleTuesdayItem>>,
    wednesday: Option<Vec<CreateAdCampaignsRequestDeliveryScheduleWednesdayItem>>,
}

impl CreateAdCampaignsRequestDeliveryScheduleBuilder {
    pub fn friday(
        mut self,
        value: Vec<CreateAdCampaignsRequestDeliveryScheduleFridayItem>,
    ) -> Self {
        self.friday = Some(value);
        self
    }

    pub fn monday(
        mut self,
        value: Vec<CreateAdCampaignsRequestDeliveryScheduleMondayItem>,
    ) -> Self {
        self.monday = Some(value);
        self
    }

    pub fn saturday(
        mut self,
        value: Vec<CreateAdCampaignsRequestDeliveryScheduleSaturdayItem>,
    ) -> Self {
        self.saturday = Some(value);
        self
    }

    pub fn sunday(
        mut self,
        value: Vec<CreateAdCampaignsRequestDeliveryScheduleSundayItem>,
    ) -> Self {
        self.sunday = Some(value);
        self
    }

    pub fn thursday(
        mut self,
        value: Vec<CreateAdCampaignsRequestDeliveryScheduleThursdayItem>,
    ) -> Self {
        self.thursday = Some(value);
        self
    }

    pub fn tuesday(
        mut self,
        value: Vec<CreateAdCampaignsRequestDeliveryScheduleTuesdayItem>,
    ) -> Self {
        self.tuesday = Some(value);
        self
    }

    pub fn wednesday(
        mut self,
        value: Vec<CreateAdCampaignsRequestDeliveryScheduleWednesdayItem>,
    ) -> Self {
        self.wednesday = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`CreateAdCampaignsRequestDeliverySchedule`].
    pub fn build(self) -> Result<CreateAdCampaignsRequestDeliverySchedule, BuildError> {
        Ok(CreateAdCampaignsRequestDeliverySchedule {
            friday: self.friday,
            monday: self.monday,
            saturday: self.saturday,
            sunday: self.sunday,
            thursday: self.thursday,
            tuesday: self.tuesday,
            wednesday: self.wednesday,
        })
    }
}
