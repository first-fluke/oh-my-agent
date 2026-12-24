# Onboarding Risk Signals (SCM)

Estimate the maintenance risk of an unfamiliar repository. Run the commands in `../references/_shared/core/git-signals.md` and read them like this:

- **Files that change most**: maintenance hotspots or unstable boundaries.
- **Commits per author**: one author with more than 60% can indicate bus-factor risk. If top contributors are inactive for 6+ months, flag continuity risk. In teams that squash merges, the numbers are approximate.
- **Files that bug fixes touch most**: a file that is also among the most changed ones is high risk.
- **Commits per month**: stable or rising suggests a healthy delivery cadence. A sudden drop of 50% or more can indicate staffing or ownership disruption, a steady decline over 6-12 months stagnation.
- **Reverts and emergency fixes**: a few per year can be normal. One every ~2 weeks suggests an unstable release or testing process. None may mean stable delivery or poor commit labeling.

## Practical Output Template

Report these sections:
- Top churn files (top 10-20)
- Ownership concentration and inactive key contributors
- Bug hotspot overlaps with churn files
- Velocity trend summary (recent 6-12 months)
- Firefighting frequency and confidence level

Always include caveats: squash merges, inconsistent commit labels, and monorepo skew.
