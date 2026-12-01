use lazy_static::lazy_static;
use regex::Regex;
use std::collections::HashSet;

lazy_static! {
    // Two or three capitalised words separated by a single space or tab (no
    // newlines, so headings/menus on separate lines don't merge into "names").
    static ref NAME_PATTERN: Regex = Regex::new(r"\b([A-Z][a-z]+(?:[ \t][A-Z][a-z]+){1,2})\b").unwrap();
    static ref STATE_PATTERN: Regex = Regex::new(
        r"\b(AL|AK|AZ|AR|CA|CO|CT|DC|DE|FL|GA|HI|ID|IL|IN|IA|KS|KY|LA|ME|MD|MA|MI|MN|MS|MO|MT|NE|NV|NH|NJ|NM|NY|NC|ND|OH|OK|OR|PA|RI|SC|SD|TN|TX|UT|VT|VA|WA|WV|WI|WY)\b"
    ).unwrap();
    static ref CITY_STATE_PATTERN: Regex = Regex::new(
        r"\b([A-Z][a-z]+(?:\s+[A-Z][a-z]+)?),?\s+(AL|AK|AZ|AR|CA|CO|CT|DC|DE|FL|GA|HI|ID|IL|IN|IA|KS|KY|LA|ME|MD|MA|MI|MN|MS|MO|MT|NE|NV|NH|NJ|NM|NY|NC|ND|OH|OK|OR|PA|RI|SC|SD|TN|TX|UT|VT|VA|WA|WV|WI|WY)\b"
    ).unwrap();
    static ref ZIP_PATTERN: Regex = Regex::new(r"\b\d{5}(?:-\d{4})?\b").unwrap();

    // Email pattern
    static ref EMAIL_PATTERN: Regex = Regex::new(
        r"(?i)\b([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})\b"
    ).unwrap();

    // Social media username patterns (@username)
    static ref USERNAME_PATTERN: Regex = Regex::new(
        r"(?:^|[^a-zA-Z0-9])@([a-zA-Z][a-zA-Z0-9_]{2,30})\b"
    ).unwrap();

    // Social media profile URL patterns
    static ref SOCIAL_URL_PATTERN: Regex = Regex::new(
        r"(?i)(?:facebook\.com|fb\.com|twitter\.com|x\.com|instagram\.com|linkedin\.com|tiktok\.com|snapchat\.com|youtube\.com|pinterest\.com)/(?:@)?([a-zA-Z0-9._-]+)"
    ).unwrap();
    
    static ref EXCLUDED_WORDS: HashSet<&'static str> = {
        let mut set = HashSet::new();
        set.insert("Phone");
        set.insert("Number");
        set.insert("Call");
        set.insert("Contact");
        set.insert("Email");
        set.insert("Address");
        set.insert("Street");
        set.insert("City");
        set.insert("State");
        set.insert("Country");
        set.insert("The");
        set.insert("This");
        set.insert("That");
        set.insert("Search");
        set.insert("Results");
        set.insert("View");
        set.insert("More");
        set.insert("Less");
        set.insert("Show");
        set.insert("Hide");
        set.insert("United States");
        set.insert("New York");
        set.insert("Los Angeles");
        set.insert("San Francisco");
        set.insert("Google");
        set.insert("Bing");
        set.insert("Yahoo");
        set.insert("Facebook");
        set.insert("Twitter");
        set.insert("Instagram");
        set.insert("Best");
        set.insert("Top");
        set.insert("Free");
        set.insert("Online");
        set.insert("Reviews");
        set.insert("About");
        set.insert("Home");
        set.insert("Business");
        set.insert("Service");
        set.insert("Services");
        set.insert("Company");
        set.insert("Companies");
        set
    };

    /// Common two-word capitalised phrases that are not names. Matched
    /// case-insensitively against every adjacent word pair of a candidate.
    static ref NON_NAME_PAIRS: HashSet<&'static str> = [
        "contact us", "about us", "merry christmas", "happy new", "new year",
        "area code", "privacy policy", "terms of", "of use", "of service",
        "sign in", "sign up", "log in", "phone number", "phone numbers",
        "reverse phone", "phone lookup", "cell phone", "caller id",
        "who called", "who is", "people search", "public records",
        "background check", "customer service", "read more", "learn more",
        "click here", "see more", "find out", "get started", "all rights",
        "rights reserved", "home page", "main menu", "skip to", "my account",
        "help center", "frequently asked", "asked questions", "united states",
        "new york", "los angeles", "san francisco", "real estate",
        "white pages", "yellow pages", "toll free", "spam call", "spam calls",
        "scam call", "robo call", "last updated", "posted by", "related searches",
        "next page", "previous page", "full name", "first name", "last name",
        "date of", "of birth", "more info", "view details", "view profile",
        "free trial", "best match", "our team", "the best", "in the", "of the",
    ]
    .into_iter()
    .collect();

    static ref US_STATES: Vec<(&'static str, &'static str)> = vec![
        ("AL", "Alabama"),
        ("AK", "Alaska"),
        ("AZ", "Arizona"),
        ("AR", "Arkansas"),
        ("CA", "California"),
        ("CO", "Colorado"),
        ("CT", "Connecticut"),
        ("DC", "District of Columbia"),
        ("DE", "Delaware"),
        ("FL", "Florida"),
        ("GA", "Georgia"),
        ("HI", "Hawaii"),
        ("ID", "Idaho"),
        ("IL", "Illinois"),
        ("IN", "Indiana"),
        ("IA", "Iowa"),
        ("KS", "Kansas"),
        ("KY", "Kentucky"),
        ("LA", "Louisiana"),
        ("ME", "Maine"),
        ("MD", "Maryland"),
        ("MA", "Massachusetts"),
        ("MI", "Michigan"),
        ("MN", "Minnesota"),
        ("MS", "Mississippi"),
        ("MO", "Missouri"),
        ("MT", "Montana"),
        ("NE", "Nebraska"),
        ("NV", "Nevada"),
        ("NH", "New Hampshire"),
        ("NJ", "New Jersey"),
        ("NM", "New Mexico"),
        ("NY", "New York"),
        ("NC", "North Carolina"),
        ("ND", "North Dakota"),
        ("OH", "Ohio"),
        ("OK", "Oklahoma"),
        ("OR", "Oregon"),
        ("PA", "Pennsylvania"),
        ("RI", "Rhode Island"),
        ("SC", "South Carolina"),
        ("SD", "South Dakota"),
        ("TN", "Tennessee"),
        ("TX", "Texas"),
        ("UT", "Utah"),
        ("VT", "Vermont"),
        ("VA", "Virginia"),
        ("WA", "Washington"),
        ("WV", "West Virginia"),
        ("WI", "Wisconsin"),
        ("WY", "Wyoming"),
    ];
}

pub fn extract_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();

    for cap in NAME_PATTERN.captures_iter(text) {
        if let Some(name_match) = cap.get(1) {
            let name = name_match.as_str();
            
            if is_plausible_name(name) {
                names.push(name.to_string());
            }
        }
    }

    names
}

/// Reject candidates that are excluded phrases, contain an excluded single
/// word (e.g. "Phone", "Search"), or contain a known non-name word pair.
fn is_plausible_name(name: &str) -> bool {
    let words: Vec<&str> = name.split_whitespace().collect();
    if words.len() < 2 || EXCLUDED_WORDS.contains(name) {
        return false;
    }
    if words.iter().any(|w| EXCLUDED_WORDS.contains(w)) {
        return false;
    }
    !words.windows(2).any(|pair| {
        let key = format!("{} {}", pair[0], pair[1]).to_lowercase();
        NON_NAME_PAIRS.contains(key.as_str())
    })
}

pub fn extract_locations(text: &str) -> Vec<String> {
    let mut locations = Vec::new();

    // Extract state abbreviations
    for cap in STATE_PATTERN.captures_iter(text) {
        if let Some(state) = cap.get(1) {
            locations.push(state.as_str().to_string());
        }
    }

    // Extract city, state combinations
    for cap in CITY_STATE_PATTERN.captures_iter(text) {
        if let (Some(city), Some(state)) = (cap.get(1), cap.get(2)) {
            locations.push(format!("{}, {}", city.as_str(), state.as_str()));
        }
    }

    // Extract full state names
    for (_, full_name) in US_STATES.iter() {
        if text.contains(full_name) {
            locations.push(full_name.to_string());
        }
    }

    // Extract zip codes
    for cap in ZIP_PATTERN.captures_iter(text) {
        if let Some(zip) = cap.get(0) {
            locations.push(zip.as_str().to_string());
        }
    }

    // Deduplicate
    let unique_locations: HashSet<String> = locations.into_iter().collect();
    unique_locations.into_iter().collect()
}

/// Extract email addresses from text
pub fn extract_emails(text: &str) -> Vec<String> {
    let mut emails = Vec::new();

    for cap in EMAIL_PATTERN.captures_iter(text) {
        if let Some(email) = cap.get(1) {
            let email_str = email.as_str().to_lowercase();
            // Filter out common false positives
            if !email_str.contains("example.com")
                && !email_str.contains("domain.com")
                && !email_str.contains("email.com")
                && !email_str.starts_with("noreply")
                && !email_str.starts_with("no-reply")
            {
                emails.push(email_str);
            }
        }
    }

    // Deduplicate
    let unique: HashSet<String> = emails.into_iter().collect();
    unique.into_iter().collect()
}

/// Extract social media usernames from text
pub fn extract_usernames(text: &str) -> Vec<String> {
    let mut usernames = Vec::new();

    // Extract @username mentions
    for cap in USERNAME_PATTERN.captures_iter(text) {
        if let Some(username) = cap.get(1) {
            let uname = username.as_str().to_lowercase();
            // Filter out common false positives
            if uname.len() > 2
                && !EXCLUDED_USERNAMES.contains(&uname.as_str())
            {
                usernames.push(uname);
            }
        }
    }

    // Extract usernames from social media URLs
    for cap in SOCIAL_URL_PATTERN.captures_iter(text) {
        if let Some(username) = cap.get(1) {
            let uname = username.as_str().to_lowercase();
            // Filter out path segments that aren't usernames
            if uname.len() > 2
                && !uname.contains('.')
                && !EXCLUDED_USERNAMES.contains(&uname.as_str())
            {
                usernames.push(uname);
            }
        }
    }

    // Deduplicate
    let unique: HashSet<String> = usernames.into_iter().collect();
    unique.into_iter().collect()
}

/// Common usernames to exclude (generic paths/words)
static EXCLUDED_USERNAMES: &[&str] = &[
    "home", "about", "contact", "help", "support", "privacy", "terms",
    "login", "signup", "register", "settings", "profile", "search",
    "share", "explore", "discover", "trending", "popular", "new",
    "user", "users", "page", "pages", "group", "groups", "event", "events",
    "photo", "photos", "video", "videos", "story", "stories", "reel", "reels",
    "post", "posts", "comment", "comments", "like", "likes", "follow", "following",
    "followers", "friends", "messages", "notifications", "watch", "shop",
    "marketplace", "gaming", "live", "news", "feed", "hashtag", "tag",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_names() {
        // Names need to be in context where they're isolated as 2-word phrases
        let text = "The owner is John Smith and his wife is Jane Doe.";
        let names = extract_names(text);
        assert!(names.contains(&"John Smith".to_string()));
        assert!(names.contains(&"Jane Doe".to_string()));
    }

    #[test]
    fn test_extract_locations() {
        let text = "Located in Philadelphia, PA 19102";
        let locations = extract_locations(text);
        assert!(locations.contains(&"PA".to_string()));
        assert!(locations.contains(&"Philadelphia, PA".to_string()));
        assert!(locations.contains(&"19102".to_string()));
    }

    #[test]
    fn test_filter_excluded_words() {
        // Single capitalized words like "Phone" won't match (pattern needs 2+ words)
        // Multi-word excluded phrases like "United States" or "New York" should be filtered
        let text = "He lives in New York and United States";
        let names = extract_names(text);
        // New York and United States are in EXCLUDED_WORDS
        assert!(!names.contains(&"New York".to_string()));
        assert!(!names.contains(&"United States".to_string()));
    }

    #[test]
    fn test_stoplist_filters_non_names() {
        let text = "Contact Us. Merry Christmas! Area Code lookup. Privacy Policy. \
                    Terms Of Use. Sign In. Phone Number. Reverse Phone. Owner: Mary Jones.";
        let names = extract_names(text);
        assert_eq!(names, vec!["Mary Jones".to_string()]);
    }

    #[test]
    fn test_names_do_not_span_lines() {
        let names = extract_names("Search Results\nJohn Smith");
        assert!(names.contains(&"John Smith".to_string()));
        assert!(!names.iter().any(|n| n.contains('\n')));
    }
}
