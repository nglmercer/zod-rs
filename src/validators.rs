use crate::schema::BuiltinValidator;

pub fn validate_builtin(v: &BuiltinValidator, s: &str) -> Option<String> {
    match v {
        BuiltinValidator::Email => validate_email(s),
        BuiltinValidator::Url => validate_url(s),
        BuiltinValidator::Uuid => validate_uuid(s),
        BuiltinValidator::UuidV4 => validate_uuid_v4(s),
        BuiltinValidator::UuidV7 => validate_uuid_v7(s),
        BuiltinValidator::Date => validate_date(s),
        BuiltinValidator::DateTime => validate_datetime(s),
        BuiltinValidator::Time => validate_time(s),
        BuiltinValidator::Ipv4 => validate_ipv4(s),
        BuiltinValidator::Ipv6 => validate_ipv6(s),
        BuiltinValidator::Ip => validate_ip(s),
        BuiltinValidator::CreditCard => validate_credit_card(s),
        BuiltinValidator::Phone => validate_phone(s),
        BuiltinValidator::HexColor => validate_hex_color(s),
        BuiltinValidator::Emoji => validate_emoji(s),
        BuiltinValidator::Base64 => validate_base64(s),
        BuiltinValidator::Cuid => validate_cuid(s),
        BuiltinValidator::Cuid2 => validate_cuid2(s),
        BuiltinValidator::NanoId => validate_nanoid(s),
        BuiltinValidator::StartsWith(prefix) => {
            if !s.starts_with(prefix) { Some(format!("must start with {:?}", prefix)) } else { None }
        }
        BuiltinValidator::EndsWith(suffix) => {
            if !s.ends_with(suffix) { Some(format!("must end with {:?}", suffix)) } else { None }
        }
        BuiltinValidator::Includes(sub) => {
            if !s.contains(sub) { Some(format!("must contain {:?}", sub)) } else { None }
        }
    }
}

fn validate_email(s: &str) -> Option<String> {
    let s = s.trim();
    let at_pos = s.rfind('@');
    if at_pos.is_none() {
        return Some("missing @ in email".into());
    }
    let at_pos = at_pos?;
    if at_pos == 0 || at_pos == s.len() - 1 {
        return Some("invalid email".into());
    }
    let local = &s[..at_pos];
    let domain = &s[at_pos + 1..];

    if local.len() > 64 || domain.len() > 255 {
        return Some("invalid email: part too long".into());
    }
    if !local.chars().all(|c| c.is_ascii_alphanumeric() || "._%+-".contains(c)) {
        return Some("invalid email: invalid chars in local part".into());
    }
    if local.starts_with('.') || local.ends_with('.') || local.contains("..") {
        return Some("invalid email: invalid dots in local part".into());
    }
    if !domain.contains('.') || domain.starts_with('.') || domain.ends_with('.') {
        return Some("invalid email: invalid domain".into());
    }
    if !domain.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.') {
        return Some("invalid email: invalid chars in domain".into());
    }
    let tld = domain.rsplit('.').next()?;
    if tld.len() < 2 {
        return Some("invalid email: TLD too short".into());
    }
    None
}

fn validate_url(s: &str) -> Option<String> {
    let s = s.trim();
    let (_, rest) = if let Some(r) = s.strip_prefix("https://") {
        ("https", r)
    } else if let Some(r) = s.strip_prefix("http://") {
        ("http", r)
    } else {
        return Some("url must start with http:// or https://".into());
    };
    if rest.is_empty() {
        return Some("url missing host".into());
    }
    let host = rest.split('/').next().unwrap_or(rest);
    if !host.contains('.') && host != "localhost" {
        return Some("url: invalid host".into());
    }
    None
}

fn validate_uuid(s: &str) -> Option<String> {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 5 { return Some("uuid must have 5 hyphen-separated parts".into()); }
    if parts[0].len() != 8 || parts[1].len() != 4 || parts[2].len() != 4 || parts[3].len() != 4 || parts[4].len() != 12 {
        return Some("uuid: invalid part lengths".into());
    }
    if !s.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Some("uuid: non-hex characters".into());
    }
    None
}

fn validate_uuid_v4(s: &str) -> Option<String> {
    if let Some(e) = validate_uuid(s) { return Some(e); }
    let version = s.chars().nth(14)?;
    if version != '4' { return Some("uuid version must be 4".into()); }
    None
}

fn validate_uuid_v7(s: &str) -> Option<String> {
    if let Some(e) = validate_uuid(s) { return Some(e); }
    let version = s.chars().nth(14)?;
    if version != '7' { return Some("uuid version must be 7".into()); }
    None
}

fn validate_date(s: &str) -> Option<String> {
    let s = s.trim();
    if s.len() != 10 { return Some("date must be YYYY-MM-DD".into()); }
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() != 3 { return Some("date must be YYYY-MM-DD".into()); }
    let year: i32 = parts[0].parse().ok()?;
    let month: u32 = parts[1].parse().ok()?;
    let day: u32 = parts[2].parse().ok()?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Some("invalid date".into());
    }
    if !(1..=9999).contains(&year) { return Some("year out of range".into()); }
    let max_day = match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    if day > max_day { return Some("invalid day for month".into()); }
    None
}

fn validate_datetime(s: &str) -> Option<String> {
    let s = s.trim();

    // Allow 'T' or space separator
    let sep = if s.contains('T') { 'T' } else { ' ' };
    let date_part = s.split(sep).next()?;
    let time_part = if let Some(idx) = s.find(sep) { &s[idx + 1..] } else { return Some("datetime missing time".into()); };

    validate_date(date_part)?;

    // Time part: HH:mm:ss or HH:mm:ss.sss with optional timezone
    let time = time_part.split(&['+', '-', 'Z'][..]).next().unwrap_or(time_part);
    let time = time.trim_end_matches('Z');

    let parts: Vec<&str> = time.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 { return Some("invalid time format".into()); }
    let hour: u32 = parts[0].parse().ok()?;
    let min: u32 = parts[1].parse().ok()?;
    if hour > 23 || min > 59 { return Some("invalid time".into()); }
    if let Some(sec_str) = parts.get(2) {
        let sec: f64 = sec_str.parse().ok()?;
        if !(0.0..60.0).contains(&sec) { return Some("invalid seconds".into()); }
    }

    // Validate timezone offset
    let remaining = &time_part[time.len()..];
    if !remaining.is_empty() && remaining != "Z" {
        if remaining.len() != 5 || !remaining.starts_with(['+', '-']) {
            return Some("invalid timezone offset".into());
        }
        let offset_parts: Vec<&str> = remaining[1..].split(':').collect();
        if offset_parts.len() == 2 {
            let oh: u32 = offset_parts[0].parse().ok()?;
            let om: u32 = offset_parts[1].parse().ok()?;
            if oh > 23 || om > 59 { return Some("invalid timezone offset".into()); }
        } else if remaining.len() == 5 {
            let oh: u32 = remaining[1..3].parse().ok()?;
            let _om: u32 = remaining[3..5].parse().ok()?;
            if oh > 23 { return Some("invalid timezone offset".into()); }
        }
    }

    None
}

fn validate_time(s: &str) -> Option<String> {
    let s = s.trim();
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() < 2 || parts.len() > 3 { return Some("time must be HH:mm:ss".into()); }
    let hour: u32 = parts[0].parse().ok()?;
    let min: u32 = parts[1].parse().ok()?;
    if hour > 23 || min > 59 { return Some("invalid time".into()); }
    if let Some(sec_str) = parts.get(2) {
        let sec: u32 = sec_str.parse().ok()?;
        if sec > 59 { return Some("invalid seconds".into()); }
    }
    None
}

fn validate_ipv4(s: &str) -> Option<String> {
    let s = s.trim();
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 4 { return Some("ipv4 must have 4 octets".into()); }
    for octet in &parts {
        let n: u32 = octet.parse().ok()?;
        if n > 255 { return Some("ipv4 octet exceeds 255".into()); }
        if octet.len() > 1 && octet.starts_with('0') { return Some("ipv4 octet has leading zero".into()); }
    }
    None
}

fn validate_ipv6(s: &str) -> Option<String> {
    let s = s.trim();
    let s = if s.starts_with('[') && s.ends_with(']') { &s[1..s.len()-1] } else { s };
    if s.is_empty() { return Some("ipv6 is empty".into()); }
    if s == "::" { return None; }

    let double_colon = s.contains("::");
    let parts: Vec<&str> = s.split(':').collect();
    let groups: Vec<&str> = parts.iter().filter(|p| !p.is_empty()).copied().collect();

    if groups.len() > 8 { return Some("ipv6: too many groups".into()); }
    if !double_colon && parts.len() != 8 { return Some("ipv6: need 8 groups".into()); }
    if double_colon && groups.len() > 7 { return Some("ipv6: too many groups".into()); }

    let mut spread = false;
    for (i, part) in parts.iter().enumerate() {
        if part.is_empty() {
            if double_colon && !spread {
                spread = true;
                continue;  // skip all consecutive empty groups from double colon
            }
            if spread && i > 0 && !parts[i.saturating_sub(1)].is_empty() {
                continue;  // trailing/leading empty allowed
            }
            continue;
        }
        if part.len() > 4 { return Some("ipv6: group too long".into()); }
        if !part.chars().all(|c| c.is_ascii_hexdigit()) { return Some("ipv6: non-hex chars".into()); }
    }
    None
}

fn validate_ip(s: &str) -> Option<String> {
    let s = s.trim();
    if s.contains(':') { validate_ipv6(s) } else { validate_ipv4(s) }
}

fn validate_credit_card(s: &str) -> Option<String> {
    let s: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    if s.len() < 13 || s.len() > 19 { return Some("credit card: wrong length".into()); }

    // Luhn algorithm
    let digits: Vec<u32> = s.chars().map(|c| c.to_digit(10).unwrap()).collect();
    let mut sum = 0u32;
    let mut alternate = false;
    for d in digits.iter().rev() {
        let mut n = *d;
        if alternate {
            n *= 2;
            if n > 9 { n -= 9; }
        }
        sum += n;
        alternate = !alternate;
    }
    if !sum.is_multiple_of(10) { return Some("credit card: failed Luhn check".into()); }
    None
}

fn validate_phone(s: &str) -> Option<String> {
    let s = s.trim();
    // E.164: +country national number
    if !s.starts_with('+') { return Some("phone must start with + (E.164)".into()); }
    let digits = &s[1..];
    if digits.len() < 7 || digits.len() > 15 { return Some("phone: wrong length".into()); }
    if !digits.chars().all(|c| c.is_ascii_digit()) { return Some("phone: non-digit chars".into()); }
    None
}

fn validate_hex_color(s: &str) -> Option<String> {
    let s = s.trim();
    if !s.starts_with('#') { return Some("hex color must start with #".into()); }
    let hex = &s[1..];
    if hex.len() != 3 && hex.len() != 6 { return Some("hex color must be 3 or 6 hex digits".into()); }
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) { return Some("hex color: non-hex chars".into()); }
    None
}

fn validate_emoji(s: &str) -> Option<String> {
    let has_emoji = s.chars().any(|c| {
        let v = c as u32;
        matches!(v,
            0x1F600..=0x1F64F | 0x1F300..=0x1F5FF | 0x1F680..=0x1F6FF |
            0x1F1E0..=0x1F1FF | 0x2600..=0x26FF | 0x2700..=0x27BF |
            0xFE00..=0xFE0F | 0x1F900..=0x1F9FF | 0x1FA00..=0x1FA6F |
            0x1FA70..=0x1FAFF | 0x200D | 0x20E3 | 0x231A..=0x231B |
            0x23E9..=0x23F3 | 0x23F8..=0x23FA | 0x25AA..=0x25AB |
            0x25B6 | 0x25C0 | 0x25FB..=0x25FE | 0x2934..=0x2935 |
            0x2B05..=0x2B07 | 0x2B1B..=0x2B1C | 0x2B50 | 0x2B55 |
            0x3030 | 0x303D | 0x3297 | 0x3299
        )
    });
    if !has_emoji { Some("must contain emoji".into()) } else { None }
}

fn validate_base64(s: &str) -> Option<String> {
    let s = s.trim();
    if s.is_empty() { return Some("base64 is empty".into()); }
    if !s.len().is_multiple_of(4) && !s.ends_with('=') && !s.len().is_multiple_of(4) {
        // Allow padding variations
    }
    if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=') {
        return Some("base64: invalid characters".into());
    }
    None
}

fn validate_cuid(s: &str) -> Option<String> {
    // CUID: c + base36 hash (typically 25 chars)
    if !s.starts_with('c') { return Some("cuid must start with 'c'".into()); }
    if s.len() < 20 || s.len() > 30 { return Some("cuid: wrong length".into()); }
    if !s.chars().all(|c| c.is_ascii_alphanumeric()) { return Some("cuid: invalid chars".into()); }
    None
}

fn validate_cuid2(s: &str) -> Option<String> {
    // CUID2: lowercase letters + digits, typically 20-30 chars
    if s.len() < 20 { return Some("cuid2 too short".into()); }
    if !s.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()) { return Some("cuid2: invalid chars (lowercase + digits)".into()); }
    None
}

fn validate_nanoid(s: &str) -> Option<String> {
    // NanoID: A-Za-z0-9_- typically 21 chars
    if s.len() < 10 { return Some("nanoid too short".into()); }
    if !s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') { return Some("nanoid: invalid chars".into()); }
    None
}
