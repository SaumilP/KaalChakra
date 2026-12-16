//! iCalendar `VALARM` support for the `.ics` feeds. The generator's events are all-day (`DTSTART;VALUE=DATE`),
//! so an alarm is expressed relative to local midnight of that day: [`Trigger::AfterStart`] fires that many
//! minutes after midnight (a morning reminder), [`Trigger::BeforeStart`] fires before it (an evening-before reminder).

/// When an alarm fires relative to the start of the event's day.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// Minutes before local midnight at the start of the day (for example 300 = 19:00 the evening before).
    BeforeStart(u32),
    /// Minutes after local midnight (for example 420 = 07:00 that day).
    AfterStart(u32),
}

impl Trigger {
    /// The RFC 5545 duration value, for example `-PT5H` or `PT7H`.
    pub fn duration(self) -> String {
        let (sign, m) = match self {
            Trigger::BeforeStart(m) => ("-", m),
            Trigger::AfterStart(m) => ("", m),
        };
        let (d, rest) = (m / 1440, m % 1440);
        let (h, mi) = (rest / 60, rest % 60);
        let mut s = format!("{sign}P");
        if d > 0 {
            s += &format!("{d}D");
        }
        if h > 0 || mi > 0 || d == 0 {
            s.push('T');
            if h > 0 {
                s += &format!("{h}H");
            }
            if mi > 0 || h == 0 {
                s += &format!("{mi}M");
            }
        }
        s
    }
}

/// One `VALARM` component (CRLF line endings, ASCII only so no line folding is needed).
pub fn valarm(trigger: Trigger) -> String {
    format!(
        "BEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:KaalChakra reminder\r\nTRIGGER;RELATED=START:{}\r\nEND:VALARM\r\n",
        trigger.duration()
    )
}

/// Insert the alarm into every `VEVENT` of an iCalendar document that does not already have one.
/// Input and output use CRLF line endings, as the generator writes them.
pub fn add_alarms(ics: &str, trigger: Trigger) -> String {
    let alarm = valarm(trigger);
    let mut out =
        String::with_capacity(ics.len() + ics.matches("END:VEVENT").count() * alarm.len());
    let mut has_alarm = false;
    for line in ics.split_inclusive("\r\n") {
        match line.trim_end() {
            "BEGIN:VEVENT" => has_alarm = false,
            "BEGIN:VALARM" => has_alarm = true,
            "END:VEVENT" if !has_alarm => out.push_str(&alarm),
            _ => {}
        }
        out.push_str(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations() {
        assert_eq!(Trigger::AfterStart(420).duration(), "PT7H");
        assert_eq!(Trigger::BeforeStart(300).duration(), "-PT5H");
        assert_eq!(Trigger::AfterStart(90).duration(), "PT1H30M");
        assert_eq!(Trigger::BeforeStart(0).duration(), "-PT0M");
        assert_eq!(Trigger::BeforeStart(1440).duration(), "-P1D");
        assert_eq!(Trigger::BeforeStart(1500).duration(), "-P1DT1H");
    }

    #[test]
    fn alarms_are_added_once_per_event() {
        let src = "BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:A\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nSUMMARY:B\r\nBEGIN:VALARM\r\nACTION:DISPLAY\r\nDESCRIPTION:x\r\nTRIGGER:PT0M\r\nEND:VALARM\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
        let out = add_alarms(src, Trigger::AfterStart(420));
        assert_eq!(out.matches("BEGIN:VALARM").count(), 2);
        assert_eq!(out.matches("TRIGGER;RELATED=START:PT7H").count(), 1);
        assert_eq!(
            add_alarms(&out, Trigger::AfterStart(420)),
            out,
            "idempotent"
        );
        assert!(out.ends_with("END:VCALENDAR\r\n"));
    }
}
