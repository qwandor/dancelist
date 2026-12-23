// Copyright 2023 the dancelist authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use chrono::{DateTime, Utc};
use chrono_tz::Tz;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct EventList {
    pub events: Vec<Event>,
    pub powered_by_message: String,
    pub plug_logo_url: String,
    pub event_list_url: String,
    pub message: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Event {
    pub slug: String,
    pub status: u8,
    pub created_at_iso: DateTime<Utc>,
    pub modified_at_iso: DateTime<Utc>,
    pub published_by_name: Option<String>,
    pub published_by_org_slug: Option<String>,
    pub start_date_time_iso: DateTime<Utc>,
    pub end_date_time_iso: DateTime<Utc>,
    pub is_all_day: bool,
    pub timezone: Tz,
    pub time_display: String,
    pub plug_url: String,
    pub banner_image_url: Option<String>,
    pub name: String,
    pub name2: Option<String>,
    pub description: String,
    pub venue_name: Option<String>,
    pub venue_address: Option<String>,
    pub venue_locale: Option<String>,
    pub venue_locale_parts: Option<VenueLocaleParts>,
    pub venue_lat: Option<f64>,
    pub venue_lon: Option<f64>,
    pub low_price: Option<u32>,
    pub high_price: Option<u32>,
    pub low_price2: Option<u32>,
    pub high_price2: Option<u32>,
    pub currency: Option<String>,
    pub is_free: bool,
    pub price_display: Option<String>,
    pub is_expanded: bool,
    pub date_grouping_label: String,
    pub interest_tags: Vec<InterestTag>,
    pub interest_slugs: Vec<String>,
    pub interests: Vec<Interest>,
    pub featured_participants: Vec<FeaturedParticipant>,
    pub subinterests: Option<Vec<EventFormat>>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct VenueLocaleParts {
    pub name3: Option<String>,
    pub name6: String,
    pub name9: String,
    pub name12: String,
    pub code12: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Interest {
    pub subs: Vec<EventFormat>,
    pub tag: InterestTag,
    pub slug: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub enum InterestTag {
    Accordion,
    Art,
    Bachata,
    Bagpipes,
    Balfolk,
    #[serde(rename = "Balfolk Amsterdam")]
    BalfolkAmsterdam,
    #[serde(rename = "Balfolk dance")]
    Balfolkdance,
    #[serde(rename = "Balfolk Fusion")]
    BalfolkFusion,
    #[serde(rename = "Balfolk limburg")]
    BalfolkLimburg,
    #[serde(rename = "Balfolk Music")]
    BalfolkMusic,
    BalfolkNL,
    #[serde(rename = "Blues Dance")]
    BluesDance,
    Boeuf,
    Campfire,
    Community,
    #[serde(rename = "Community Service")]
    CommunityService,
    #[serde(rename = "Contra Dance")]
    ContraDance,
    #[serde(rename = "Couple dance")]
    CoupleDance,
    Dance,
    DancingBodies,
    #[serde(rename = "Diatonic accordeon")]
    DiatonicAccordeon,
    #[serde(rename = "Diatonic Accordion")]
    DiatonicAccordion,
    #[serde(rename = "Dog Training")]
    DogTraining,
    #[serde(rename = "Double Bass")]
    DoubleBass,
    #[serde(rename = "Dutch Folk")]
    DutchFolk,
    #[serde(rename = "Electric Guitar")]
    ElectricGuitar,
    #[serde(rename = "European Folk")]
    EuropeanFolk,
    Fantasy,
    #[serde(rename = "Fest Noz")]
    FestNoz,
    #[serde(rename = "Flemish Folk")]
    FlemishFolk,
    #[serde(rename = "Folk Dance")]
    FolkDance,
    #[serde(rename = "Folk Music")]
    FolkMusic,
    #[serde(rename = "Folk Singing")]
    FolkSinging,
    #[serde(rename = "Forró Dance")]
    ForroDance,
    France,
    #[serde(rename = "French Folk")]
    FrenchFolk,
    Fusion,
    Guitar,
    #[serde(rename = "Historical dance")]
    HistoricalDance,
    History,
    Historyland,
    Hondenschool,
    Hondentraining,
    #[serde(rename = "Hurdy-gurdy")]
    HurdyGurdy,
    Improvisation,
    #[serde(rename = "Irish Dance")]
    IrishDance,
    #[serde(rename = "Italian Folk")]
    ItalianFolk,
    Jam,
    Larp,
    #[serde(rename = "Live music")]
    LiveMusic,
    Mandolin,
    Melodica,
    Middeleeuwen,
    Milonga,
    Music,
    NeoTrad,
    Outdoor,
    Partnerdance,
    Permacultuur,
    #[serde(rename = "Polish Dance")]
    PolishDance,
    Potluck,
    #[serde(rename = "Salsa Dance")]
    SalsaDance,
    Saxophone,
    Session,
    #[serde(rename = "Silk Pill")]
    SilkPill,
    Singing,
    #[serde(rename = "Social Dance")]
    SocialDance,
    Spirituality,
    #[serde(rename = "String instruments")]
    StringInstruments,
    #[serde(rename = "Swedish Folk")]
    SwedishFolk,
    #[serde(rename = "Swedish Folk Dance")]
    SwedishFolkDance,
    #[serde(rename = "Swedish Traditional Music")]
    SwedishTraditionalMusic,
    Tango,
    #[serde(rename = "Tango Argentino")]
    TangoArgentino,
    Teacher,
    #[serde(rename = "Traditional dance")]
    TraditionalDance,
    #[serde(rename = "Traditional music")]
    TraditionalMusic,
    #[serde(rename = "Trad Music")]
    TradMusic,
    Trance,
    Violin,
    #[serde(rename = "West Coast Swing")]
    WestCoastSwing,
    Whistle,
    Workshop,
    Zeisles,
    Zouk,
    #[serde(rename = "Zzz- not cleaned")]
    Zzz,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
pub enum EventFormat {
    #[default]
    #[serde(rename = "Accordion Workshop")]
    AccordionWorkshop,
    Advanced,
    Bal,
    Balfolk,
    BalfolkNL,
    #[serde(rename = "Balmuziek leren")]
    BalmuziekLeren,
    Buurtvereniging,
    Class,
    #[serde(rename = "Community Association")]
    CommunityAssociation,
    Concert,
    Course,
    Dance,
    #[serde(rename = "Dance Class")]
    DanceClass,
    DancingBodies,
    Dansavond,
    #[serde(rename = "Dansen leren")]
    DansenLeren,
    Dansles,
    Event,
    Festival,
    Flashmob,
    Folkbal,
    FolkBal,
    Intensive,
    Jam,
    Learning,
    Les,
    #[serde(rename = "Lesson-series")]
    LessonSeries,
    #[serde(rename = "Live Music")]
    LiveMusic,
    #[serde(rename = "Live Muziek")]
    LiveMuziek,
    Meeting,
    #[serde(rename = "Music Class")]
    MusicClass,
    Musiekles,
    Optreden,
    Organisator,
    Organiser,
    Overig,
    Party,
    Performance,
    Piano,
    Practica,
    Social,
    #[serde(rename = "Social Class")]
    SocialClass,
    #[serde(rename = "Social dance")]
    Socialdance,
    #[serde(rename = "Social Dance")]
    SocialDance,
    #[serde(rename = "Social Dancing")]
    SocialDancing,
    Sociales,
    #[serde(rename = "Social evening")]
    SocialEvening,
    Teacher,
    Tuinderij,
    #[serde(rename = "Vrij dansen")]
    VrijDansen,
    Workshop,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct FeaturedParticipant {
    pub kind: u8,
    pub slug: String,
    pub name: String,
    pub subtitle: Option<String>,
    pub create_date_iso: DateTime<Utc>,
    pub readable_create_date: String,
    pub event_readable_time: String,
    pub image_url: Option<String>,
    pub thumb_image_url: Option<String>,
    pub status: u8,
    pub plug_url: Option<String>,
}
