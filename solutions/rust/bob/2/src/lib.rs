pub fn reply(message: &str) -> &str {
    let trimmed = message.trim();
    if trimmed == "" {
        return "Fine. Be that way!";
    }
    let question = trimmed.ends_with("?");
    let shouting = !trimmed.contains(char::is_lowercase) && trimmed.contains(char::is_alphabetic);
    if shouting && question {
        "Calm down, I know what I'm doing!"
    } else if shouting {
        "Whoa, chill out!"
    } else if question {
        "Sure."
    } else {
        "Whatever."
    }
}
