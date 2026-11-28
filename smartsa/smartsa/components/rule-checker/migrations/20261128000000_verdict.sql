-- One row per checked pair: the model's answer after the votes, not the
-- finding, so the quote check runs again on every hit.
CREATE TABLE verdict (
    key        TEXT    PRIMARY KEY NOT NULL,
    rule_id    TEXT    NOT NULL,
    model      TEXT    NOT NULL,
    violation  INTEGER NOT NULL,
    line       INTEGER NULL,
    quote      TEXT    NULL,
    reason     TEXT    NULL,
    created_at INTEGER NOT NULL,
    used_at    INTEGER NOT NULL
);

CREATE INDEX verdict_used_at ON verdict (used_at);
