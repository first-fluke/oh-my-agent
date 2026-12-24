# Skill Configuration

A skill with settings names a section of `.agents/oma-config.yaml` and a defaults file in its own
`config/` folder. Read each key from the first place that sets it:

1. What the user asked for in this run.
2. The named section of `.agents/oma-config.yaml`.
3. The skill's `config/` file.

Write the user's lasting settings to `.agents/oma-config.yaml`; `oma update` overwrites the skill's
`config/` file.
