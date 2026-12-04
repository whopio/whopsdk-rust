pub use crate::prelude::*;

/// Hours the campaign runs in each week, keyed by day, in the account's scheduling time zone. Each window runs from `start` to `end` on the hour, with `24:00` for midnight. A day's windows can't overlap or touch. A day that's empty or left out doesn't run. The schedule is replaced as a whole. `null` runs at every hour. Only for campaigns that own the budget. Setting one removes the schedules its ad groups set for themselves.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct UpdateAdCampaignsRequestDeliverySchedule {
    /// Windows the campaign runs in on Friday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub friday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleFridayItem>>,
    /// Windows the campaign runs in on Monday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleMondayItem>>,
    /// Windows the campaign runs in on Saturday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saturday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleSaturdayItem>>,
    /// Windows the campaign runs in on Sunday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sunday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleSundayItem>>,
    /// Windows the campaign runs in on Thursday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thursday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleThursdayItem>>,
    /// Windows the campaign runs in on Tuesday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tuesday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleTuesdayItem>>,
    /// Windows the campaign runs in on Wednesday.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wednesday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleWednesdayItem>>,
}

impl UpdateAdCampaignsRequestDeliverySchedule {
    pub fn builder() -> UpdateAdCampaignsRequestDeliveryScheduleBuilder {
        <UpdateAdCampaignsRequestDeliveryScheduleBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct UpdateAdCampaignsRequestDeliveryScheduleBuilder {
    friday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleFridayItem>>,
    monday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleMondayItem>>,
    saturday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleSaturdayItem>>,
    sunday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleSundayItem>>,
    thursday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleThursdayItem>>,
    tuesday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleTuesdayItem>>,
    wednesday: Option<Vec<UpdateAdCampaignsRequestDeliveryScheduleWednesdayItem>>,
}

impl UpdateAdCampaignsRequestDeliveryScheduleBuilder {
    pub fn friday(
        mut self,
        value: Vec<UpdateAdCampaignsRequestDeliveryScheduleFridayItem>,
    ) -> Self {
        self.friday = Some(value);
        self
    }

    pub fn monday(
        mut self,
        value: Vec<UpdateAdCampaignsRequestDeliveryScheduleMondayItem>,
    ) -> Self {
        self.monday = Some(value);
        self
    }

    pub fn saturday(
        mut self,
        value: Vec<UpdateAdCampaignsRequestDeliveryScheduleSaturdayItem>,
    ) -> Self {
        self.saturday = Some(value);
        self
    }

    pub fn sunday(
        mut self,
        value: Vec<UpdateAdCampaignsRequestDeliveryScheduleSundayItem>,
    ) -> Self {
        self.sunday = Some(value);
        self
    }

    pub fn thursday(
        mut self,
        value: Vec<UpdateAdCampaignsRequestDeliveryScheduleThursdayItem>,
    ) -> Self {
        self.thursday = Some(value);
        self
    }

    pub fn tuesday(
        mut self,
        value: Vec<UpdateAdCampaignsRequestDeliveryScheduleTuesdayItem>,
    ) -> Self {
        self.tuesday = Some(value);
        self
    }

    pub fn wednesday(
        mut self,
        value: Vec<UpdateAdCampaignsRequestDeliveryScheduleWednesdayItem>,
    ) -> Self {
        self.wednesday = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`UpdateAdCampaignsRequestDeliverySchedule`].
    pub fn build(self) -> Result<UpdateAdCampaignsRequestDeliverySchedule, BuildError> {
        Ok(UpdateAdCampaignsRequestDeliverySchedule {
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
