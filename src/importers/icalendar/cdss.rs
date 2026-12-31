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

use super::{EventParts, IcalendarSource};
use crate::model::{dancestyle::DanceStyle, event::Event};
use eyre::Report;
use log::warn;

pub struct Cdss;

impl IcalendarSource for Cdss {
    const URLS: &'static [&'static str] = &[
        "https://cdss.org/events/list/?ical=1",
        "https://cdss.org/events/list/page/2/?ical=1",
        "https://cdss.org/events/list/page/3/?ical=1",
        "https://cdss.org/events/list/page/4/?ical=1",
        "https://cdss.org/events/list/page/5/?ical=1",
        "https://cdss.org/events/list/page/6/?ical=1",
        "https://cdss.org/events/list/page/7/?ical=1",
        "https://cdss.org/events/list/page/8/?ical=1",
        "https://cdss.org/events/list/page/9/?ical=1",
        "https://cdss.org/events/list/page/10/?ical=1",
        "https://cdss.org/events/list/page/11/?ical=1",
        "https://cdss.org/events/list/page/12/?ical=1",
        "https://cdss.org/events/list/page/13/?ical=1",
        "https://cdss.org/events/list/page/14/?ical=1",
        "https://cdss.org/events/list/page/15/?ical=1",
        "https://cdss.org/events/list/?tribe_eventcategory%5B0%5D=143&ical=1",
        "https://cdss.org/events/list/?tribe_eventcategory%5B0%5D=162&ical=1",
    ];
    const DEFAULT_ORGANISATION: &'static str = "CDSS";

    fn workshop(parts: &EventParts) -> bool {
        let summary_lower = parts.summary.to_lowercase();
        let description_lower = parts.description.to_lowercase();
        summary_lower.contains("class")
            || (description_lower.contains("lesson") && !description_lower.contains("no lesson"))
            || description_lower.contains("“learn the ropes")
            || description_lower.contains("[learn the ropes")
            || description_lower.contains("basic instruction at")
            || description_lower.contains("basics for new folks")
            || description_lower.contains("basics session")
            || description_lower.contains("basics/review session")
            || description_lower.contains("beginner class")
            || description_lower.contains("beginner instruction")
            || description_lower.contains("beginner introduction")
            || description_lower.contains("beginner session")
            || description_lower.contains("beginner teaching")
            || description_lower.contains("beginner workshop")
            || description_lower.contains("beginner’s session")
            || description_lower.contains("beginner’s workshop")
            || description_lower.contains("beginners introduction")
            || description_lower.contains("beginners session")
            || description_lower.contains("beginners workshop")
            || description_lower.contains("beginners’ workshop")
            || description_lower.contains("beginning workshop")
            || description_lower.contains("class on the basics")
            || description_lower.contains("dance instruction")
            || description_lower.contains("dance workshop")
            || description_lower.contains("instruction at")
            || description_lower.contains("intro basics")
            || description_lower.contains("intro class")
            || description_lower.contains("intro session")
            || description_lower.contains("intro/refresher workshop")
            || description_lower.contains("introduction or review")
            || description_lower.contains("introduction to english dance basics")
            || description_lower.contains("introductory session")
            || description_lower.contains("introductory workshop")
            || description_lower.contains("new dancer intro")
            || description_lower.contains("newcomer session")
            || description_lower.contains("newcomers")
            || description_lower.contains("orientation session")
            || description_lower.contains("refresher session")
            || description_lower.contains("review of contra dance basics")
            || description_lower.contains("review of figures")
            || description_lower.contains("skills class")
            || description_lower.contains("skills session")
            || description_lower.contains("teaching at")
            || description_lower.contains("workshop")
    }

    fn social(parts: &EventParts) -> bool {
        let summary_lower = parts.summary.to_lowercase();
        !summary_lower.contains("class")
    }

    fn styles(parts: &EventParts) -> Vec<DanceStyle> {
        let categories = parts.categories.as_deref().unwrap_or_default();
        let summary_lowercase = parts.summary.to_lowercase();

        if categories.iter().any(|category| category == "Online Event")
            || summary_lowercase.contains("online")
        {
            // Ignore online events.
            return vec![];
        }

        let mut styles = Vec::new();
        if categories.iter().any(|category| category == "Contra Dance") {
            styles.push(DanceStyle::Contra);
        }
        if categories
            .iter()
            .any(|category| category == "English Country Dance")
        {
            styles.push(DanceStyle::EnglishCountryDance);
        }
        if summary_lowercase.contains("bal folk") || summary_lowercase.contains("balfolk") {
            styles.push(DanceStyle::Balfolk);
        }
        if summary_lowercase.contains("contra") {
            styles.push(DanceStyle::Contra);
        }
        styles.sort();
        styles.dedup();
        styles
    }

    #[expect(clippy::get_first)]
    fn location(parts: &EventParts) -> Result<Option<(String, Option<String>, String)>, Report> {
        let Some(location_parts) = parts.location_parts.as_ref() else {
            warn!("Event missing location.");
            return Ok(None);
        };
        if location_parts.len() < 2 {
            return Ok(Some(("USA".to_owned(), None, "".to_string())));
        } else if location_parts.len() == 2 {
            return Ok(Some((
                "USA".to_owned(),
                location_parts.get(1).cloned(),
                location_parts.get(0).cloned().unwrap_or_default(),
            )));
        }
        let mut country = location_parts[location_parts.len() - 1].to_owned();
        if country == "United States" {
            country = "USA".to_owned();
        } else if country == "United Kingdom" {
            country = "UK".to_owned();
        }
        let (state, city) = if ["Canada", "USA"].contains(&country.as_str()) {
            if location_parts[location_parts.len() - 2]
                .chars()
                .any(|c| c.is_numeric())
            {
                // Skip postcode
                (
                    Some(location_parts[location_parts.len() - 3].to_owned()),
                    location_parts[location_parts.len() - 4].to_owned(),
                )
            } else {
                (
                    Some(location_parts[location_parts.len() - 2].to_owned()),
                    location_parts[location_parts.len() - 3].to_owned(),
                )
            }
        } else {
            (None, location_parts[location_parts.len() - 3].to_owned())
        };
        Ok(Some((country, state, city)))
    }

    fn fixup(mut event: Event) -> Option<Event> {
        event.name = shorten_name(&event.name);
        apply_fixes(&mut event);
        if (event.name == "NACDS Contra Dance"
            && event
                .details
                .as_deref()
                .unwrap_or_default()
                .starts_with("We meet in the gym at Faith Presbyterian Church"))
            || event
                .name
                .starts_with("Second Friday Bread & Roses Fusion Dance")
        {
            // Filter out bogus duplicate events.
            return None;
        }
        Some(event)
    }
}

fn shorten_name(name: &str) -> String {
    name.trim_start_matches("Portland Country Dance Community ")
        .trim_start_matches("Contra Dance with ")
        .trim_end_matches(" - Asheville NC")
        .trim_end_matches(" (Masks Optional)")
        .trim_end_matches(" of Macon County, NC")
        .trim_end_matches(" in Dallas")
        .trim_end_matches(" in Peterborough, NH")
        .trim_end_matches(" in Philadelphia")
        .trim_end_matches(" in Carrollton, TX")
        .trim_end_matches(" in Nelson, NH")
        .trim_end_matches(" in South Bend, IN")
        .trim_end_matches(" in Van Nuys")
        .trim_end_matches("—Richmond, VT")
        .trim_end_matches(", Vermont")
        .replace("Berkeley, CA", "Berkeley")
        .replace("Brownsville, VT", "Brownsville")
        .replace("Cornwall, VT", "Cornwall")
        .replace("Dover NH", "Dover")
        .replace("Dover, NH", "Dover")
        .replace("Hayward CA", "Hayward")
        .replace("Hayward, CA", "Hayward")
        .replace("Lancaster, PA", "Lancaster")
        .replace("Lewisburg, PA", "Lewisburg")
        .replace("Moab, UT", "Moab")
        .replace("Norwich, VT", "Norwich")
        .replace("Richmond VA", "Richmond")
        .replace("Richmond, VA", "Richmond")
        .replace("Rochester, NY", "Rochester")
        .replace("San Marcos, TX", "San Marcos")
        .replace("Vancouver, BC Canada", "Vancouver")
        .replace("Williamsburg (VA)", "Williamsburg")
        .to_owned()
}

/// Apply fixes for specific event series.
fn apply_fixes(event: &mut Event) {
    let details_lower = event.details.as_deref().unwrap_or_default().to_lowercase();
    if event.price.is_none() {
        if details_lower.contains("admission by donation") {
            event.price = Some("donation".to_string());
        } else if details_lower.contains("cost: free.") {
            event.price = Some("free".to_string());
        }
    }

    if event.organisation.as_deref() == Some("NBCDS") {
        event.organisation = Some("North Bay Country Dance Society".to_string());
    }

    #[expect(clippy::single_match)]
    match (event.city.as_str(), event.state.as_deref()) {
        ("Henrico", Some("VA")) => {
            event.city = "Richmond".to_string();
        }
        _ => {}
    }
    match event.name.as_str() {
        "2nd Saturdays Contra Dance" | "4th Saturdays Contra Dance" if event.city == "Portland" => {
            event
                .links
                .insert(0, "https://portlandcountrydance.org/upcoming/".to_string());
        }
        "3rd Friday Contra Dance in Old Mesilla" => {
            event.name = "3rd Friday Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.snmmds.org/snmmds-schedule.html".to_string());
            event.workshop = true;
            event.price = Some("$8-$10".to_string());
        }
        "3rd Friday Hot Springs NC Contradance" => {
            event.name = "Hot Springs Contradance".to_string();
        }
        "3rd Saturday Contra Dance" if event.city == "Philadelphia" => {
            event
                .links
                .insert(0, "https://3rdsaturday.thursdaycontra.com/".to_string());
        }
        "3rd Saturdays Contra Dance, Grass Valley CA" => {
            event.name = "3rd Saturdays Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.contradancenc.org/".to_string());
        }
        "4th Saturday Kingston, NH, Contra Dance!" => {
            event.name = "Kingston Contra Dance".to_string();
        }
        "4th Sunday Monthly Albuquerque, NM Contra Dance" => {
            event.name = "4th Sunday Albuquerque Contra Dance".to_string();
            event
                .links
                .insert(0, "https://folkmads.org/events/".to_string());
        }
        "Albany Contra Dance" => {
            event.links.insert(
                0,
                "https://www.danceflurry.org/series/albany-contra/".to_string(),
            );
        }
        "Alice Raibourn & The Mystic Gorillas" => {
            event.name = "Gainesville Old Time Dance Society Contra Dance".to_string();
            event.links.insert(0, "https://godsdance.org/".to_string());
            event.country = "USA".to_string();
            event.state = Some("FL".to_string());
            event.city = "Gainesville".to_string();
        }
        "All-Ages Community Barn Dance" => {
            event.links.insert(
                0,
                "https://fvfs.org/WordPress/events/barn-dance/".to_string(),
            );
        }
        "Anaheim Contra Dance" => {
            event.links.insert(
                0,
                "https://www.thelivingtradition.org/tltbodydance.html".to_string(),
            );
        }
        "Ann Arbor Tuesday English Country Dance" => {
            event.name = "Tuesday English Country Dance".to_string();
            event
                .links
                .insert(0, "https://aactmad.org/english-country".to_string());
        }
        "Annapolis Contra Dance: delightful live music, excellent callers and friendly community" =>
        {
            event.name = "Annapolis Contra Dance".to_string();
        }
        "Annapolis English Country Dance: delightful live music, excellent callers and friendly community" =>
        {
            event.name = "Annapolis English Country Dance".to_string();
        }
        "Asheville English Country Dance for All" => {
            event.name = "English Country Dance for All".to_string();
            event.links.insert(
                0,
                "https://oldfarmersball.com/english-country-dance/".to_string(),
            );
        }
        "Asheville Sunday Afternoon English Country Dance"
        | "Asheville Wednesday Evening English Country Dance" => {
            event.name = "English Country Dance".to_string();
            event.links.insert(
                0,
                "https://oldfarmersball.com/english-country-dance/".to_string(),
            );
        }
        "Ashland Country Dancers - English Country Dance" => {
            event.name = "Ashland Country Dancers".to_string();
            event.links.insert(
                0,
                "http://www.heatherandrose.org/activities/ongoing.shtml".to_string(),
            );
        }
        "Austin English Country Dance"
        | "Austin Third Saturday Contra Dance"
        | "Austin 3rd Saturday Contra Dance"
        | "3rd Saturday Contra Dance in Austin" => {
            event
                .links
                .insert(0, "https://taada.us/wp/events/".to_string());
        }
        "BACDS Peninsula English Country Dance" => {
            event.links.insert(
                0,
                "https://www.bacds.org/series/english/peninsula/".to_string(),
            );
        }
        "Baltimore Folk Music Society Wednesday Contra Dance" => {
            event
                .links
                .insert(0, "https://www.bfms.org/squarecontra.php".to_string());
        }
        "Baton Rouge Contra Dance" => {
            event.links.insert(
                0,
                "https://louisianacontrasandsquares.com/events.html".to_string(),
            );
        }
        "St. Alban's Contra Dance" | "St. Alban's Contra Dance in Baton Rouge" => {
            event.name = "St. Alban's Contra Dance".to_string();
            event.links.insert(
                0,
                "https://louisianacontrasandsquares.com/events.html".to_string(),
            );
        }
        "Berea 4th Saturday English Country Dance" => {
            event.links.insert(
                0,
                "https://www.berea-folk-circle.org/english-country-dance".to_string(),
            );
        }
        "Big Scioty Contra Dance" => {
            event
                .links
                .insert(0, "https://bigscioty.com/dance-schedule/".to_owned());
        }
        "Berkeley Experienced English Dance 4th Sat" => {
            event.links.insert(
                0,
                "https://bacds.org/series/english/berkeley_sat/".to_string(),
            );
        }
        "Birdsboro Contra Dance" => {
            event
                .links
                .insert(0, "https://birdsborocontra.org/our-schedule/".to_string());
            event.workshop = true;
            if event.price.is_none() {
                event.price = Some("$10-$20".to_string());
            }
        }
        "Blacksburg Contra Dance" => {
            event.links.insert(
                0,
                "https://blacksburgcontradance.com/contradance.html".to_string(),
            );
            event.workshop = true;
        }
        "Bloomington Contra Dance" => {
            event
                .links
                .insert(0, "https://bloomingtoncontra.org/events/".to_string());
        }
        "Buena Vista 1st Saturday Community Contra & Band Jam" => {
            event.name = "Buena Vista Community Contra & Band Jam".to_string();
            event
                .links
                .insert(0, "http://www.arkvalleymusicanddance.org/".to_string());
            event.state = Some("CO".to_string());
            event.city = "Buena Vista".to_string();
        }
        "Community Contra Dance in Buena Vista, CO" | "Buena Vista Community Contra Dance" => {
            event.name = "Buena Vista Community Contra Dance".to_owned();
            event
                .links
                .insert(0, "http://www.arkvalleymusicanddance.org/".to_string());
            event.state = Some("CO".to_string());
            event.city = "Buena Vista".to_string();
        }
        "Capital English Country Dancers" => {
            event.links.insert(
                0,
                "https://www.danceflurry.org/series/capital-english-country-dancers/".to_string(),
            );
            if event.state.as_deref() == Some("Troy") {
                event.state = Some("NY".to_string());
                event.city = "Troy".to_string();
            }
        }
        "Carolina English Country Dancers Saturday Dance" => {
            event.name = "Carolina English Country Dancers".to_string();
            event
                .links
                .insert(0, "https://carolinaenglishcountrydance.com/".to_string());
        }
        "Carrboro First Saturday Contra Dance" => {
            event
                .links
                .insert(0, "https://firstsaturdaycontra.com/".to_string());
        }
        "CDK Contra Dance"
        | "CDK Contra & Square Dance"
        | "Just For Fun - Country Dance Kalamazoo" => {
            event
                .links
                .insert(0, "https://www.countrydancinginkalamazoo.com/".to_string());
        }
        "Central Illinois English Country Dance" => {
            event
                .links
                .insert(0, "http://www.centralillinoisecd.org/#sched".to_string());
        }
        "Chattanooga Contra Dance" => {
            event
                .links
                .insert(0, "https://www.contranooga.dance/".to_string());
            if event.price.is_none() {
                event.price = Some("$10-$15".to_string());
            }
        }
        "Chicagoland English Country Dance" => {
            if event.city == "Glenview" {
                event.links.insert(
                    0,
                    "https://chicagolandecd.org/local-dancing/evanston-ecd/".to_string(),
                );
                event.state = Some("IL".to_string());
            } else {
                event.links.insert(
                    0,
                    "https://chicagolandecd.org/chicagoland-west-ecd/".to_string(),
                );
            }
        }
        "Chicago Contra Dance" | "Monday Night Contra & Square Dance" => {
            event
                .links
                .insert(0, "https://www.chicagobarndance.org/calendar/".to_string());
        }
        "Childgrove English Country Dance" => {
            event
                .links
                .insert(0, "https://www.childgrove.org/".to_string());
        }
        "Circle Left" => {
            event.links.insert(
                0,
                "https://www.queercontradance.org/circleleft.html".to_string(),
            );
        }
        "Cleveland Thursday English Country Dance"
        | "Cleveland Second Friday English Country Dance" => {
            event
                .links
                .insert(0, "https://englishcountryorg.wordpress.com/".to_string());
        }
        "Common Floor Contra Dance" => {
            event
                .links
                .insert(0, "https://www.commonfloorcontra.dance/".to_string());
        }
        "Community Contra Dance" if event.city == "Heber City" => {
            event
                .links
                .insert(0, "https://www.sleepysunstudios.net/".to_string());
        }
        "Concord NH English Country Dance"
        | "Concord NH 1st Sunday English Country Dance series"
        | "Concord NH 3rd Sunday English Country Dance series" => {
            event.name = "Concord English Country Dance".to_string();
            event.links.insert(0, "https://nhecds.free.nf/".to_string());
        }
        "Contra, Scottish and English dance for all!" => {
            event.name = "Contra, Scottish and English dance for all".to_string();
            event
                .links
                .insert(0, "https://cdny.org/calendar-events".to_string());
            event.styles.push(DanceStyle::ScottishCountryDance);
            if event.price.as_deref() == Some("$10-$20") {
                event.price = Some("$10-$25".to_string());
            }
        }
        "Contra & Square Dance - Grand River Folk Art Society" => {
            event.name = "Contra & Square Dance".to_string();
            if matches!(event.organisation.as_deref(), None | Some("CDSS")) {
                event.organisation = Some("Grand River Folk Art Society".to_string());
            }
            event.links.insert(
                0,
                "https://sites.google.com/view/grandriverfolkarts/dances".to_string(),
            );
        }
        "Contra Dance" if event.city == "Carrollton" && event.state.as_deref() == Some("TX") => {
            event.links.insert(0, "https://www.nttds.org/".to_string());
        }
        "Pikes Peak Contra Dance in Colorado Springs" => {
            event.name = "Pikes Peak Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.pptdcontra.com/".to_string());
        }
        "Contra Dance" | "Colorado Springs Contra Dance" if event.city == "Colorado Springs" => {
            event
                .links
                .insert(0, "https://www.pptdcontra.com/".to_string());
        }
        "Contra Dance" if event.city == "Lewisburg" && event.state.as_deref() == Some("TX") => {
            event.links.insert(
                0,
                "https://lewisburgcontra.wixsite.com/lewisburgcontradance".to_string(),
            );
        }
        "Contra Dance in Lewisburg" => {
            event.links.insert(
                0,
                "https://lewisburgcontra.wixsite.com/lewisburgcontradance".to_string(),
            );
        }
        "Contra Dance at Tapestry Folkdance Center" => {
            event
                .links
                .insert(0, "https://www.tapestryfolkdance.org/contra".to_string());
            event.workshop = true;
        }
        "Contra for all!" if event.city == "New York" => {
            event.name = "Contra for all".to_string();
            event
                .links
                .insert(0, "https://cdny.org/calendar-events".to_string());
            event.workshop = true;
        }
        "Techno Contra Dance at Tapestry Folkdance Center" => {
            event
                .links
                .insert(0, "https://www.tapestryfolkdance.org/contra".to_string());
        }
        "ContraATL Weekly Dance" => {
            event.workshop = true;
            event
                .links
                .insert(0, "https://contradance.org/".to_string());
        }
        "Culver City ECD" => {
            event
                .links
                .insert(0, "https://culvercityecd.com/".to_string());
        }
        "Denver Contra Dance" => {
            event
                .links
                .insert(0, "https://www.cfootmad.org/".to_string());
        }
        "Dover 2nd Friday New England Traditional Dance" => {
            event.name = "Dover New England Traditional Dance".to_string();
            event.links.insert(
                0,
                "https://manylives-oneworld.com/dave-bateman/dover-dance/".to_string(),
            );
        }
        "Dover English Country Dancers - Monthly Dance" => {
            event.name = "Dover Monthly English Country Dance".to_string();
            event.links.insert(
                0,
                "https://sites.google.com/view/dover-ecd/home".to_string(),
            );
            event.state = Some("DE".to_string());
            event.country = "USA".to_string();
        }
        "Dover Contradance" => {
            event
                .links
                .insert(0, "https://doverdance.free.nf/?i=1".to_string());
        }
        "East Derry Contra Dance!" => {
            event
                .links
                .insert(0, "https://www.wordworthy2.org/".to_string());
            event.name = "East Derry Contra Dance".to_string();
        }
        "ECD Atlanta Regular Dance" | "English Country Dance Atlanta" => {
            event
                .links
                .insert(0, "https://ecdatlanta.org/schedule.htm".to_string());
        }
        "English Country Dance" if event.city == "Asheville" => {
            event.links.insert(
                0,
                "https://oldfarmersball.com/english-country-dance/".to_string(),
            );
        }
        "English Country Dance" | "2nd Saturday English Country Dance"
            if event.city == "Dallas" =>
        {
            event.name = "English Country Dance".to_string();
            event.links.insert(0, "https://www.nttds.org/".to_string());
        }
        "English Country Dance" if event.city == "Richmond" => {
            event.links.insert(
                0,
                "http://burlingtoncountrydancers.org/english-country-dance-series/".to_string(),
            );
        }
        "English Country Dancing in Brunswick, Maine" => {
            event.name = "English Country Dancing in Brunswick".to_string();
            event
                .links
                .insert(0, "https://folkdancers.org/BrunswickECD.html".to_string());
        }
        "English Country Dance - Country Dance Kalamazoo" => {
            event.name = "CDK English Country Dance".to_string();
            event
                .links
                .insert(0, "https://www.countrydancinginkalamazoo.com/".to_string());
        }
        "English Country Dance - Norwich" => {
            event.name = "English Country Dance".to_string();
        }
        "English Country Dance Class in Norwich" => {
            event.name = "English Country Dance Class".to_string();
        }
        "English Country Dance on Mondays in Gainesville" => {
            event.name = "Gainesville English Country Dance".to_string();
            event.country = "USA".to_string();
            event.state = Some("FL".to_string());
            event.city = "Gainesville".to_string();
            if event.price.as_deref() == Some("$5") {
                event.price = Some("$10".to_string());
            }
        }
        "English Country Dance for all" if event.city == "New York" => {
            event
                .links
                .insert(0, "https://cdny.org/calendar-events".to_string());
            if event.price.as_deref() == Some("$10-$20") {
                event.price = Some("$10-$25".to_string());
            }
        }
        "First Saturday Contra at Guiding Star Grange"
        | "Third Saturday Contra at Guiding Star Grange"
        | "Third Friday Contra at Guiding Star Grange"
        | "Fifth Friday Contra at Guiding Star Grange" => {
            event.name = "Contra at Guiding Star Grange".to_string();
            event.links.insert(
                0,
                "https://www.guidingstargrange.org/events.html".to_string(),
            );
        }
        "English Country Dance at Tapestry Folkdance Center" => {
            event.workshop = false;
            event.links.insert(
                0,
                "https://www.tapestryfolkdance.org/english-country-dance".to_string(),
            );
        }
        "Columbia (SC) Contra Dance"
        | "Columbia Contra Dance at Arsenal Hill Center"
        | "Columbia Contra Dance at Arsenal Hill Park"
        | "Contra Dance at Lake Murray Contra Hall" => {
            event.name = "Columbia Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.contracola.org/".to_string());
        }
        "Contra at Guiding Star Grange" => {
            event.links.insert(
                0,
                "https://www.guidingstargrange.org/events.html".to_string(),
            );
        }
        "Contra Caller Workshop" if event.city == "Nashville" => {
            event.links.insert(
                0,
                "https://www.nashvillecountrydancers.org/contra-dances".to_string(),
            );
            event.social = false;
            if event.price.is_none() {
                event.price = Some("free".to_string());
            }
        }
        "Contra for a Cause"
        | "Contra for a Cause!"
        | "Contra Dance for a Cause"
        | "Contra Dance for a Cause!" => {
            event.name = "Contra for a Cause".to_string();
            event
                .links
                .insert(0, "https://www.kofc109.com/contra".to_string());
        }
        "Contra Dance in Shelburne, VT" => {
            event.name = "Queen City Contra".to_string();
            event
                .links
                .insert(0, "https://queencitycontras.com/schedule".to_string());
        }
        "Contra Dance in St Louis" => {
            event
                .links
                .insert(0, "https://www.childgrove.org/".to_string());
        }
        "Houston Contra Dance" => {
            event.links.insert(0, "https://hatds.org/".to_string());
        }
        "Contra Dancing in Houston, TX" => {
            event.name = "Contra Dance".to_string();
            event.links.insert(0, "https://hatds.org/".to_string());
        }
        "Dancing with Jane Austen" => {
            event
                .links
                .insert(0, "https://www.woosterdance.com/".to_string());
        }
        "English Country Dance Classes in Pasadena" => {
            event.name = "English Country Dance Class".to_string();
            event.links.insert(
                0,
                "https://historicalteaanddance.org/#Tuesdaydances".to_string(),
            );
            event.workshop = true;
            event.social = false;
        }
        "English Country Dance in Norwich" => {
            event.name = "English Country Dance".to_string();
            event.links.insert(
                0,
                "https://davidmillstonedance.com/davids-dance-calendar/".to_string(),
            );
        }
        "English Country Dance in Pittsburgh" => {
            event.name = "English Country Dance".to_string();
            event.links.insert(0, "https://cdssp.org/".to_string());
        }
        "English country dance (following international folk dance) in Glen Ellyn" => {
            event.name = "English Country Dance".to_string();
            event.links.insert(
                0,
                "https://www.chicagolandecd.org/local-dancing".to_string(),
            );
            event.styles.insert(0, DanceStyle::Balfolk);
        }
        "English Country Dancing" if event.city == "Luray" || event.city == "Penn Laird" => {
            event.links.insert(
                0,
                "https://sites.google.com/site/svcwed/home-1/2027-monthly-dances".to_string(),
            );
            event.price = Some("free".to_string());
        }
        "Folklore Society of Greater Washington (FSGW) English Country Dance" => {
            event.name = "FSGW English Country Dance".to_string();
        }
        "Four Corners Barn Dance!" => {
            event.name = "Four Corners Barn Dance".to_string();
            event.links.insert(
                0,
                "https://www.fourcornersarts.org/concerts-events/".to_string(),
            );
        }
        "Fourth Friday Experienced Contra at Guiding Star Grange" => {
            event.name = "Experienced Contra at Guiding Star Grange".to_string();
            event.links.insert(
                0,
                "https://www.guidingstargrange.org/events.html".to_string(),
            );
        }
        "Fourth Saturday Contras with Loose Shoes" => {
            event.name = "Fourth Saturday Contra".to_string();
            event.workshop = true;
        }
        "Friday Contra Dance, Nashville TN" => {
            event.name = "Friday Contra Dance".to_string();
            event.links.insert(
                0,
                "https://www.nashvillecountrydancers.org/contra-dances".to_string(),
            );
        }
        "Friday Night Contra & Square Dance" => {
            event
                .links
                .insert(0, "https://fsgw.org/Friday-contra-square-dance".to_string());
        }
        "Friday Night Contra at Glen Echo, Maryland" => {
            event.name = "Friday Night Contra at Glen Echo".to_string();
            event
                .links
                .insert(0, "https://www.fridaynightdance.com/".to_string());
        }
        "Friends of Traditional Dance Contra" => {
            event.links.insert(0, "https://fotd.org/".to_string());
        }
        "Floyd Contra Dance" => {
            event
                .links
                .insert(0, "https://www.floydcontradance.org/".to_string());
        }
        "Flying Shoes First Friday Community Dance & Contra Dance" => {
            event.name = "Flying Shoes Community Dance & Contra Dance".to_string();
            event.links.insert(
                0,
                "https://belfastflyingshoes.org/first-friday-dances/".to_string(),
            );
        }
        "Gainesville Florida English Country Dance" => {
            event.name = "Gainesville English Country Dance".to_string();
            event.country = "USA".to_string();
            event.state = Some("FL".to_string());
            event.city = "Gainesville".to_string();
        }
        "Gentle English (Swarthmore PA)" => {
            event.name = "Gentle English".to_string();
            event
                .links
                .insert(0, "https://parkavenuecontra.org/GentleEnglish".to_string());
            if event.state.as_deref() == Some("Swarthmore") {
                event.state = Some("PA".to_string());
                event.city = "Swarthmore".to_string();
            }
        }
        "Gentle English Country Dance" => {
            event
                .links
                .insert(0, "https://bfms.org/gentleEnglish.php".to_string());
        }
        "Goshen, IN Contra Dance"
        | "Goshen Community Contra Dance"
        | "Contra dance with live music and caller"
            if event.city == "Goshen" =>
        {
            event.name = "Goshen Community Contra Dance".to_string();
            event.links.insert(0, "https://godancing.org/".to_string());
            if event.price.as_deref() == Some("$3-$18") {
                event.price = Some("$3-$8".to_string());
            }
        }
        "Grand Junction ECD" => {
            event.links.insert(
                0,
                "https://www.fifthreelmusicanddance.com/items/english-country-dance".to_string(),
            );
        }
        "Groton Grange Contra Dance" | "Groton Grange Contra Dance!" => {
            event.name = "Groton Grange Contra Dance".to_string();
            event.links.insert(
                0,
                "https://grotongrange.org/events/contra-dance/".to_string(),
            );
        }
        "Hartford Community Dance's 2nd Saturday Contra Dance"
        | "Hartford Community Dance’s 2nd Saturday Contra Dance" => {
            event.name = "Hartfort Community Dance Contra".to_string();
            event.links.insert(
                0,
                "https://www.hcdance.org/quiet-corner-contra/".to_string(),
            );
        }
        "Hayward Contra" | "Hayward Contra Dance" => {
            event
                .links
                .insert(0, "https://sfbaycontra.org/".to_string());
        }
        "Houston Area Traditional Dance Society 1st Sunday English Country Dance" => {
            event.name = "1st Sunday English Country Dance".to_string();
            event
                .links
                .insert(0, "https://hatds.org/ecd#hatds".to_string());
        }
        "Houston Area Traditional Dance Society 3rd Sunday English Country Dance" => {
            event.name = "3rd Sunday English Country Dance".to_string();
            event
                .links
                .insert(0, "https://hatds.org/ecd#hatds".to_string());
        }
        "Houston Area Traditional Dance Society 5th Sunday English Country Dance" => {
            event.name = "5th Sunday English Country Dance".to_string();
            event
                .links
                .insert(0, "https://hatds.org/ecd#hatds".to_string());
        }
        "Houston English Country Dance" => {
            event
                .links
                .insert(0, "https://hatds.org/ecd#hatds".to_string());
        }
        "English Country Dance in Houston" => {
            event.name = "English Country Dance".to_string();
            event
                .links
                .insert(0, "https://hatds.org/ecd#hatds".to_string());
        }
        "Hudson Valley Contra Dance" => {
            event
                .links
                .insert(0, "https://www.hudsonvalleydance.org/contra".to_string());
        }
        "Hudson Valley Country Dancers - Port Ewen English Country Dance" => {
            event.name = "Port Ewen English Country Dance".to_string();
            event.links.insert(
                0,
                "https://www.hudsonvalleydance.org/english-country-1".to_string(),
            );
            if event.organisation.as_deref() == Some("cdss") {
                event.organisation = Some("Hudson Valley Country Dancers".to_string());
            }
        }
        "Indy Contra Dance" | "Indy Family Folk Dance" => {
            event
                .links
                .insert(0, "https://www.indycontra.org/".to_string());
        }
        "Indy English Country Dance" => {
            event
                .links
                .insert(0, "https://sites.google.com/view/indyecd/".to_string());
        }
        "Jax Contra Dance" | "Jax Contra" => {
            event.links.insert(0, "https://jaxcontra.org/".to_string());
        }
        "Lake City Contra Dance" => {
            event
                .links
                .insert(0, "https://seattledance.org/contra/lakecity/".to_string());
        }
        "Lambertville Country Dancers (English Country Dance in Newtown, PA)"
        | "Lambertville Country Dancers (English Country Dance in Princeton, NJ)" => {
            event.name = "Lambertville Country Dancers".to_string();
            event
                .links
                .insert(0, "https://lambertvillecountrydancers.org/".to_string());
        }
        "Lancaster Contra Dance" | "Lancaster Monthly Contra Dance" => {
            event
                .links
                .insert(0, "https://lancastercontra.org/".to_string());
        }
        "Las Vegas Contra Dance" => {
            event
                .links
                .insert(0, "https://www.lasvegascontradance.org/".to_string());
        }
        "Lawrence Barn Dance Association Contra"
        | "Lawrence Barn Dance Association Contra Dance"
        | "Community Contra Dance"
            if event.city == "Lawrence" =>
        {
            event.links.insert(
                0,
                "https://lawrencecontra.wordpress.com/calendar/".to_string(),
            );
        }
        "Lenox Contra Dance" => {
            event
                .links
                .insert(0, "https://lenoxcontradance.org/sched.php".to_string());
        }
        "Lewiston Contra Dance" => {
            event.links.insert(
                0,
                "https://sites.google.com/view/lewistoncontradance/home".to_string(),
            );
        }
        "LITMA Contradance" | "LITMA Smithtown Contradance" => {
            event.links.insert(0, "https://litma.org/".to_string());
        }
        "Louisville Contra Dance" | "Louisville Third-Saturday Contra Dance" => {
            event.links.insert(
                0,
                "https://www.louisvillecountrydancers.org/dance-with-us-1".to_string(),
            );
        }
        "Louisville English Country Dance" => {
            event
                .links
                .insert(0, "https://www.louisvilleecd.org/".to_string());
        }
        "Macatawa, Michigan Contra Dance" => {
            event.name = "Macatawa Contra Dance".to_owned();
        }
        "Marin English Dance (Mill Valley CA)" => {
            event.name = "Marin English Dance".to_string();
            event
                .links
                .insert(0, "https://nbcds.org/english-country-dance/".to_string());
        }
        "Mendocino English Country Dance" => {
            event
                .links
                .insert(0, "https://www.mendoecd.org/events/".to_string());
        }
        "Midway Community Contra Dance" | "Midway (Utah) Community Contra Dance" => {
            event.name = "Midway Community Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.midwaycommunitydance.com/".to_string());
        }
        "Milford NH Contra Dance" => {
            event.name = "Milford Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.milfordnhcontradance.org/".to_string());
        }
        "Missoula Folklore Society Contra Dance" | "3rd Saturday Contra Dance - Missoula" => {
            event.name = "Missoula Folklore Society Contra Dance".to_string();
            event.links.insert(
                0,
                "https://www.missoulafolk.org/dance-schedule-vizne".to_string(),
            );
        }
        "Missoula Folklore Society English Country Dance" | "English Country Dance in Missoula" => {
            event.links.insert(
                0,
                "https://www.missoulafolk.org/english-country-dancing".to_string(),
            );
        }
        "Moab, Utah Contra Dance" => {
            event.name = "Moab Contra Dance".to_string();
        }
        "Monrovia English Country Dance" => {
            event
                .links
                .insert(0, "https://monroviaecd.org/".to_string());
        }
        "Monterey Contra Dance" => {
            event
                .links
                .insert(0, "https://montereycontradance.org/index.html".to_string());
        }
        "Monthly American Folk Dance and Contra Series at Children's Museum of Oak Ridge" => {
            event.name = "Knoxville Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.knoxvillecontra.org/schedule".to_string());
        }
        "Monthly Contra Dance in Harrisburg, PA" => {
            event.name = "Harrisburg Contra Dance".to_owned();
            event.links.insert(
                0,
                "https://www.harrisburgcontra.org/schedule.html".to_owned(),
            );
        }
        "Montpelier Contra Dance" => {
            event
                .links
                .insert(0, "https://www.montpeliercontradance.org/".to_string());
        }
        "Monday Cincinnati Contra Dance" | "Cincinnati Monday Night Contra" => {
            event.price = Some("$2-$5".to_string());
            if event.state.is_none() {
                event.state = Some("OH".to_string());
                event.country = "USA".to_string();
            }
            event.links.insert(
                0,
                "https://www.cincinnaticontradance.org/dance-schedule".to_string(),
            );
        }
        "Nelson (NH) Monday Night Contra Dance" => {
            event.name = "Nelson Monday Night Contra Dance".to_string();
            event.links.insert(
                0,
                "https://www.monadnockfolk.org/contra-dances/the-nelson-monday-night-dance/"
                    .to_string(),
            );
        }
        "Monday Contra Dance" if event.city == "Nelson" => {
            event.links.insert(
                0,
                "https://www.monadnockfolk.org/contra-dances/the-nelson-monday-night-dance/"
                    .to_string(),
            );
        }
        "Monday Evening English Country Dance in Baltimore" => {
            event.name = "Monday Evening English Country Dance".to_string();
            event
                .links
                .insert(0, "https://www.bfms.org/mondayDance.php".to_string());
        }
        "Monday Night English Country Dance" if &event.city == "Baltimore" => {
            event
                .links
                .insert(0, "https://www.bfms.org/mondayDance.php".to_string());
        }
        "Monday Night Contra Dance at the Laurel Theater" => {
            event.name = "Contra Dance at the Laurel Theater".to_string();
            event
                .links
                .insert(0, "https://www.knoxvillecontra.org/schedule".to_string());
        }
        "Monday Night Dance" | "Knoxville Monday Night Contra" if &event.city == "Knoxville" => {
            event
                .links
                .insert(0, "https://www.knoxvillecontra.org/schedule".to_string());
        }
        "Mountain City Contra Dance" => {
            event
                .links
                .insert(0, "https://mountaincityplayhouse.com/events/".to_string());
            if event.price.as_deref() == Some("$5") {
                event.price = Some("$5-$15".to_string());
            }
        }
        "Mystic Contra Dance" | "Mystic Pie Dance" | "Mystic Pie Dance!" => {
            event.links.insert(
                0,
                "https://mysticpiedance.wixsite.com/mystic-pie-dance".to_string(),
            );
            event.name = event.name.trim_end_matches('!').to_string();
            if event.price.as_deref() == Some("$3-$10") {
                event.price = Some("$7-$10".to_string());
            }
        }
        "Nashville English Country Dance"
        | "Nashville Monday Night English Country Dance Class" => {
            event.links.insert(
                0,
                "https://www.nashvillecountrydancers.org/english-country-dances".to_string(),
            );
        }
        "Nashville Second Sunday English Country Dances"
        | "Nashville’s Second Sunday English Country Dance"
        | "2nd Sunday English Country Dance in Nashville" => {
            event.name = "Nashville Second Sunday English Country Dance".to_string();
            event.links.insert(
                0,
                "https://www.nashvillecountrydancers.org/english-country-dances".to_string(),
            );
        }
        "North Alabama Country Dance Society - Contra Dance"
        | "North Alabama Country Dance Society - NACDS Contra Dance" => {
            event.name = "NACDS Contra Dance".to_string();
            event
                .links
                .insert(0, "http://huntsvillecontra.dance/nacds/".to_string());
        }
        "North Jersey English Country Dancers"
        | "North Jersey English Country Dancers, 2nd and 4th Sundays" => {
            event.name = "North Jersey English Country Dancers".to_string();
            event.links.insert(
                0,
                "https://www.northjerseyenglishcountrydancers.org/".to_string(),
            );
        }
        "Norwich 2nd Saturday Contradance" => {
            event.links.insert(
                0,
                "https://muskegmusic.org/norwich-contra-dancing".to_string(),
            );
            event.price = Some("$10-$20".to_string());
        }
        "Old Farmers Ball Contra Dance" => {
            event
                .links
                .insert(0, "https://oldfarmersball.com/thursday-dance/".to_string());
            if event.price.is_none() {
                event.price = Some("$10-$12".to_string());
            }
        }
        "Orlando Contra Dance" => {
            event.links.insert(
                0,
                "https://orlandocontra.org/dances-and-events/".to_string(),
            );
        }
        "Ottawa Contra Dance" => {
            event
                .links
                .insert(0, "https://ottawacontra.ca/".to_string());
        }
        "Parish Center for the Arts Barn Dance" => {
            event.links.insert(
                0,
                "https://parisharts.square.site/barn-contra-dance".to_string(),
            );
            event.city = "Westford".to_string();
            event.state = Some("MA".to_string());
        }
        "Park Avenue Contra (Swarthmore PA)" => {
            event.name = "Park Avenue Contra".to_string();
            event.city = "Swarthmore".to_string();
            event.state = Some("PA".to_string());
            event
                .links
                .insert(0, "https://parkavenuecontra.org/".to_string());
        }
        "Fourth Friday Contra Dance in Phoenix" => {
            event.name = "Fourth Friday Contra Dance".to_string();
            event.links.insert(0, "https://phxtmd.org/".to_string());
        }
        "Peterborough (NH) Contra Dance" => {
            event.name = "Peterborough Contra Dance".to_string();
            event.links.insert(
                0,
                "https://www.monadnockfolk.org/contra-dances/peterborough-contra-dance/"
                    .to_string(),
            );
        }
        "Phoenix 4th Friday Contra Dance" => {
            event.links.insert(0, "https://phxtmd.org/".to_string());
        }
        "Second Saturday Contra in Phoenix" => {
            event.name = "Second Saturday Contra".to_string();
            event.links.insert(0, "https://phxtmd.org/".to_string());
        }
        "Phoenix English Country Dancers" => {
            event
                .links
                .insert(0, "https://phxtmd.org/english-dance".to_string());
        }
        "Pittsburgh Contra Dance" => {
            event
                .links
                .insert(0, "https://pittsburghcontra.org/".to_string());
        }
        "Port Townsend Community Dance" => {
            event
                .links
                .insert(0, "https://ptcommunitydance.org/".to_string());
        }
        "Princeton Country Dancers' Combination Contra and English Country Dance" => {
            event
                .links
                .insert(0, "https://www.princetoncountrydancers.org/".to_string());
            event.workshop = true;
            event.name = "Princeton Country Dancers' Combination Dance".to_string();
        }
        "Princeton Country Dancers’ Contra Dance" => {
            event
                .links
                .insert(0, "https://www.princetoncountrydancers.org/".to_string());
        }
        "Princeton Country Dancers' English Country Dance" => {
            event.name = "Princeton English Country Dance".to_string();
            event.workshop = true;
            event
                .links
                .insert(0, "https://www.princetoncountrydancers.org/".to_string());
        }
        "Quiet Corner Contra Dance" | "Quiet Corner Contra Dance!" => {
            event.name = "Quiet Corner Contra Dance".to_string();
            event.links.insert(
                0,
                "https://www.hcdance.org/quiet-corner-contra/".to_string(),
            );
        }
        "Richmond English Country Dance" | "Richmond Wednesday English Country Dance" => {
            event.links.insert(
                0,
                "https://colonialdanceclubofrichmond.com/english-dance-calendar".to_string(),
            );
        }
        "Richmond Saturday Night Contra Dance" => {
            event.name = "Saturday Night Contra Dance".to_string();
        }
        "Richmond Saturday Evening Contra Dance, Sponsored by TADAMS" => {
            event.name = "Richmond Saturday Evening Contra Dance".to_string();
            event
                .links
                .insert(0, "https://tadamsva.org/dances/".to_string());
        }
        "Richmond Sunday Afternoon Contra Dance, Sponsored by TADAMS" => {
            event.name = "Richmond Sunday Afternoon Contra Dance".to_string();
            event
                .links
                .insert(0, "https://tadamsva.org/dances/".to_string());
        }
        "Richmond 2nd Sunday Afternoon Contra Dance" => {
            event
                .links
                .insert(0, "https://tadamsva.org/dances/".to_string());
        }
        "Rivanna Contra Dance (near Charlottesville, VA)" => {
            event.name = "Rivanna Contra Dance".to_string();
            event
                .links
                .insert(0, "https://rivannacontra.org/".to_string());
        }
        "Roseville CA First Sunday English Country Dance" => {
            event.name = "Roseville English Country Dance".to_string();
            event
                .links
                .insert(0, "https://sactocds.wordpress.com/".to_string());
        }
        "Sacramento English Country Dance (Third Sunday)" => {
            event.name = "Sacramento English Country Dance".to_string();
            event
                .links
                .insert(0, "https://sactocds.wordpress.com/".to_string());
        }
        "Sacramento (CA) Contra Dance, 2nd and 4th Saturdays" => {
            event.name = "Sacramento Contra Dance".to_string();
            event
                .links
                .insert(0, "https://sactocds.wordpress.com/".to_string());
        }
        "Saint Louis Queer Contra" => {
            event
                .links
                .insert(0, "https://www.shedances.org/".to_string());
        }
        "San Antonio Contra Dance" => {
            event
                .links
                .insert(0, "https://www.satxcontra.org/".to_string());
        }
        "San Francisco Contra Dance" => {
            event.links.insert(
                0,
                "https://bacds.org/series/contra/san_francisco_wed/".to_string(),
            );
        }
        "San Luis Obispo Monthly Contra Dance" => {
            event
                .links
                .insert(0, "https://www.cccds.org/schedule/".to_string());
        }
        "San Rafael Contra Dance & Lesson" => {
            event.name = "San Rafael Contra Dance".to_string();
            event
                .links
                .insert(0, "https://nbcds.org/contra-dance/".to_string());
        }
        "Santa Fe Contra Dance" => {
            event
                .links
                .insert(0, "https://folkmads.org/events/".to_string());
            event.price = Some("$10".to_string());
        }
        "Santa Rosa Contra" => {
            event
                .links
                .insert(0, "https://nbcds.org/contra-dance/".to_string());
        }
        "Saturday Contra in Cincinnati" => {
            event.links.insert(
                0,
                "https://www.cincinnaticontradance.org/dance-schedule".to_string(),
            );
        }
        "Scissortail Contra Dance in Oklahoma City"
        | "Scissortail Contra Dance in Norman, OK"
        | "Scissortail Contra Dance in Tulsa, OK" => {
            event.name = "Scissortail Contra Dance".to_string();
            event
                .links
                .insert(0, "https://scissortail.org/calendar/".to_string());
        }
        "Oklahoma City Contra Dance" => {
            event
                .links
                .insert(0, "https://scissortail.org/".to_string());
        }
        "Scissortail English Country Dance in Oklahoma City"
        | "Scissortail English Country Dance in Norman, OK" => {
            event.name = "Scissortail English Country Dance".to_string();
            event
                .links
                .insert(0, "https://scissortail.org/calendar/".to_string());
        }
        "Seattle English Country Weeknight Dance" => {
            event
                .links
                .insert(0, "https://www.seattledance.org/english/".to_string());
        }
        "Seacoast Contra Dance" => {
            event
                .links
                .insert(0, "https://seacoastcontra.com/".to_string());
        }
        "Sebastopol 1st and 3rd Sunday English Dance"
        | "Sebastopol 5th Sunday Advanced English Dance" => {
            event
                .links
                .insert(0, "https://nbcds.org/english-country-dance/".to_string());
        }
        "Second Saturday Contra" if event.city == "Chandler" || event.city == "Mesa" => {
            event.links.insert(0, "https://phxtmd.org/".to_string());
        }
        "Second Saturday BFMS Contra Dance"
        | "Second Saturday Baltimore Folk Music Society Contra Dance" => {
            event.name = "Second Saturday BFMS Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.bfms.org/saturdayDance.php".to_string());
        }
        "Second Saturday TopHill Music Contradance Party at Guiding Star Grange" => {
            event.name = "TopHill Music Contradance Party".to_string();
            event.links.insert(
                0,
                "https://www.guidingstargrange.org/events.html".to_string(),
            );
        }
        "Second/Fourth Wednesday English Country Dance at Guiding Star Grange"
        | "Wednesday English Country Dance at Guiding Star Grange" => {
            event.name = "English Country Dance at Guiding Star Grange".to_string();
            event.links.insert(
                0,
                "https://www.guidingstargrange.org/events.html".to_string(),
            );
        }
        "South Florida Contradance" | "South Florida Contra Dances" => {
            event.name = "South Florida Contradance".to_string();
            event
                .links
                .insert(0, "https://southfloridacontradance.com/".to_string());
        }
        "Space Coast Contra Dance" => {
            event.links.insert(
                0,
                "https://spacecoastcontra.org/calendar-upcoming-contra-dances/".to_string(),
            );
        }
        "Spokane Folklore Society's 1st, 3rd, and 5th Wednesday Contra Dances" => {
            event.name = "Spokane Folklore Society Contra Dance".to_string();
            event
                .links
                .insert(0, "https://spokanefolklore.org/".to_string());
        }
        "Sunday Afternoon Dancing Planet Contra Dance" => {
            event.name = "Dancing Planet Contra Dance".to_string();
            event.links.insert(
                0,
                "https://dancingplanetproductions.com/contra/".to_string(),
            );
        }
        "Swingin' Tern Contra Dance" => {
            event
                .links
                .insert(0, "https://folkproject.org/swingin-tern/".to_string());
        }
        "Syracuse Country Dancers ECD"
        | "Syracuse Country Dancers Contra Dance"
        | "Syracuse English Country Dance" => {
            event.links.insert(
                0,
                "https://syracusecountrydancers.org/upcoming-dances/".to_string(),
            );
        }
        "Tallahassee Contra Dance" | "Tally Contra Dance" => {
            event
                .links
                .insert(0, "https://www.tallydancer.com/".to_string());
        }
        "TECDA Friday Evening Dance" | "TECDA Tuesday Evening English Country Dance" => {
            event
                .links
                .insert(0, "https://www.tecda.ca/weekly_dances.html".to_string());
        }
        "TFOOTD (Tampa) Contra Dance" => {
            event
                .links
                .insert(0, "https://tampabaycontra.com/".to_string());
        }
        "The Asheville Monday Night Contra Dance" => {
            event.name = "Asheville Monday Night Contra Dance".to_string();
        }
        "Gainesville Old Time Dance Society Contra Dance" => {
            event.name = "Third Friday Gainesville Old Time Dance Society Contra Dance".to_string();
            event.links.insert(0, "https://godsdance.org/".to_string());
            event.country = "USA".to_string();
            event.state = Some("FL".to_string());
            event.city = "Gainesville".to_string();
            event.workshop = true;
            event.price = Some("$5-$10".to_string());
        }
        "Third Sunday English Regency Dancing & Tea in Van Nuys, CA" => {
            event.name = "Third Sunday English Regency Dancing & Tea".to_string();
            event.links.insert(
                0,
                "https://www.valleyareaenglishregencysociety.org/about.html".to_string(),
            );
        }
        "Third Sunday English Regency Dancing" | "Third Thursday English Regency Dancing" => {
            event.links.insert(
                0,
                "https://www.valleyareaenglishregencysociety.org/about.html".to_string(),
            );
        }
        "Third Thursday English Regency Dancing in Simi Valley" => {
            event.name = "Third Thursday English Regency Dancing".to_string();
            event.links.insert(
                0,
                "https://www.valleyareaenglishregencysociety.org/about.html".to_string(),
            );
        }
        "Thursday Contra Dance" if event.city == "Philadelphia" => {
            event
                .links
                .insert(0, "https://thursdaycontra.com/".to_string());
        }
        "Toronto Contra Dance" => {
            event
                .links
                .insert(0, "https://www.tcdance.org/".to_string());
        }
        "Traditional Dancing in Norfolk, VA" => {
            event.name = "Traditional Dancing in Norfolk".to_string();
            event
                .links
                .insert(0, "https://norfolkcontradance.com/".to_string());
            event.workshop = true;
            if event.price.is_none() {
                event.price = Some("$12-$15".to_string());
            }
        }
        "Tucson Contra Dance" => {
            event
                .links
                .insert(0, "https://tucsoncontradancers.org/".to_string());
            event.price = Some("$5-$10".to_string());
        }
        "Village Green English Country Dancers' Weekly Classes" => {
            event.links.insert(
                0,
                "https://villagegreenenglishdancers.org/membership-and-classes/".to_string(),
            );
        }
        "Wednesday Night Contra Dance" | "Wednesday Night Contra Dance BFMS"
            if event.city == "Baltimore" =>
        {
            event
                .links
                .insert(0, "https://www.bfms.org/squarecontra.php".to_string());
        }
        "Weekly Austin Contra Dance" => {
            event
                .links
                .insert(0, "https://taada.us/wp/events/".to_string());
            event
                .links
                .insert(0, "https://austinbarndancers.org/".to_string());
            if event.price.is_none() {
                event.price = Some("free".to_string());
            }
        }
        "Williamsburg Tuesday Night English Dance" => {
            event
                .links
                .insert(0, "https://williamsburgheritagedancers.org/".to_string());
        }
        "Williamstown, MA Contra Dance" => {
            event.name = "Williamstown Contra Dance".to_string();
            event
                .links
                .insert(0, "https://northberkshiredance.org/".to_string());
            if event.price.is_none() {
                event.price = Some("$12-$20".to_string());
            }
        }
        "Wooster Contra Dance" => {
            event
                .links
                .insert(0, "https://www.woosterdance.com/contra".to_string());
        }
        "Wooster English Country Dance" => {
            event
                .links
                .insert(0, "https://www.woosterdance.com/".to_string());
        }
        "Worcester Contra Dance" | "Worcester Contra Dance!" => {
            event.name = "Worcester Contra Dance".to_string();
            event
                .links
                .insert(0, "https://www.worcesterdance.org/".to_string());
        }
        "Valley Contra Dance" => {
            event
                .links
                .insert(0, "https://valleycontradance.org/".to_string());
        }
        "Valparaiso Old Time Dance Society Contra Dance" => {
            event
                .links
                .insert(0, "https://valpo.chicagobarndance.com/".to_string());
        }
        "Verona, VA Monday Night Contra Dance" => {
            event.name = "Verona Monday Night Contra Dance".to_string();
            event.links.insert(
                0,
                "https://shenandoahvalleycontradance.weebly.com/monday-night-contra.html"
                    .to_string(),
            );
        }
        "Wasatch Contras Third Saturday Monthly Contra Dance" => {
            event.name = "Wasatch Contra Dance".to_string();
            event
                .links
                .insert(0, "https://wasatchcontras.org/".to_string());
        }
        "York Region English Country Dancers" => {
            event.links.insert(0, "https://www.yrecd.ca/".to_string());
        }
        _ => {}
    }

    match (event.city.as_str(), event.state.as_deref()) {
        ("401 Chapman St", Some("Greenfield")) => {
            event.city = "Greenfield".to_string();
            event.state = Some("MA".to_string());
        }
        ("1101 Poyntz Ave.", Some("Manhattan")) => {
            event.city = "Manhattan".to_string();
            event.state = Some("KS".to_string());
        }
        ("9 Genevieve Circle", Some("Asheville")) => {
            event.city = "Asheville".to_string();
            event.state = Some("NC".to_string());
        }
        ("1316 E Cheery Lynn Rd", Some("Phoenix")) => {
            event.city = "Phoenix".to_string();
            event.state = Some("AZ".to_string());
        }
        ("1428 W. 9th Ave", Some("Spokane")) => {
            event.city = "Spokane".to_string();
            event.state = Some("WA".to_string());
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_location() {
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![]),
                ..Default::default()
            })
            .unwrap(),
            Some(("USA".to_string(), None, "".to_string()))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec!["CA".to_string()]),
                ..Default::default()
            })
            .unwrap(),
            Some(("USA".to_string(), None, "".to_string()))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec!["City".to_string(), "CA".to_string()]),
                ..Default::default()
            })
            .unwrap(),
            Some((
                "USA".to_string(),
                Some("CA".to_string()),
                "City".to_string()
            ))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "123 Some Street".to_string(),
                    "Hayward".to_string(),
                    "CA".to_string(),
                    "94541".to_string(),
                    "USA".to_string(),
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some((
                "USA".to_string(),
                Some("CA".to_string()),
                "Hayward".to_string(),
            ))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "Pittsburgh".to_string(),
                    "PA".to_string(),
                    "1234".to_string(),
                    "USA".to_string(),
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some((
                "USA".to_string(),
                Some("PA".to_string()),
                "Pittsburgh".to_string(),
            ))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "Toronto".to_string(),
                    "Ontario".to_string(),
                    "1234".to_string(),
                    "Canada".to_string(),
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some((
                "Canada".to_string(),
                Some("Ontario".to_string()),
                "Toronto".to_string(),
            ))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "London".to_string(),
                    "N10AB".to_string(),
                    "United Kingdom".to_string()
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some(("UK".to_string(), None, "London".to_string()))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "Venue Name".to_string(),
                    "Address".to_string(),
                    "London".to_string(),
                    "N10AB".to_string(),
                    "United Kingdom".to_string()
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some(("UK".to_string(), None, "London".to_string()))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "Venue Name".to_string(),
                    "Address".to_string(),
                    "Asheville".to_string(),
                    "NC".to_string(),
                    "United States".to_string(),
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some((
                "USA".to_string(),
                Some("NC".to_string()),
                "Asheville".to_string()
            ))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "Venue Name".to_string(),
                    "Address".to_string(),
                    "Toronto".to_string(),
                    "Ontario".to_string(),
                    "Canada".to_string(),
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some((
                "Canada".to_string(),
                Some("Ontario".to_string()),
                "Toronto".to_string()
            ))
        );
        assert_eq!(
            Cdss::location(&EventParts {
                location_parts: Some(vec![
                    "Venue Name".to_string(),
                    "Address".to_string(),
                    "Toronto".to_string(),
                    "Ontario".to_string(),
                    "M4M 1H3".to_string(),
                    "Canada".to_string(),
                ]),
                ..Default::default()
            })
            .unwrap(),
            Some((
                "Canada".to_string(),
                Some("Ontario".to_string()),
                "Toronto".to_string()
            ))
        );
    }
}
