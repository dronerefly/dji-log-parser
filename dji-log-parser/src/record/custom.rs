use binrw::binread;
use jiff::tz::Offset;
use jiff::Timestamp;
use serde::Serialize;
#[cfg(target_arch = "wasm32")]
use tsify_next::Tsify;

use crate::utils::timestamp_millis;

#[binread]
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
#[br(little, import { version: u8 })]
#[cfg_attr(target_arch = "wasm32", derive(Tsify))]
pub struct Custom {
    /// 1 when a photo is taken, written when the shutter is pressed, before the camera records
    /// show the photo. Not written by the recent aircraft (Mini 4 Pro, Air 3S…)
    pub camera_shoot: u8,
    /// 1 when a video recording starts and 2 when it stops
    pub video_shoot: u8,
    pub h_speed: f32,
    pub distance: f32,
    /// In seconds up to v2, then in milliseconds
    #[br(
        map = |x: i64| if version <= 2 {
            Timestamp::from_second(x).unwrap_or_default()
        } else {
            timestamp_millis(x)
        },
        // We ensure the year is between 2010 and 2100 to avoid invalid data
        assert((2011..2100).contains(&Offset::UTC.to_datetime(update_timestamp).year()))
    )]
    #[cfg_attr(target_arch = "wasm32", tsify(type = "string"))]
    pub update_timestamp: Timestamp,
}
