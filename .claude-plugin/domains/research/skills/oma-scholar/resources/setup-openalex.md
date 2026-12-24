# OpenAlex API Key Setup (Optional)

OpenAlex powers paper search and, during Generate mode, backfills a missing DOI, venue, and year. **The skill works without a key**; a key gives you your own, larger daily budget.

## When you need this

- You search often, or generate sidecars from raw text/LaTeX where the DOI is not visible
- You share your IP address with others (company, campus)
- OpenAlex answers 429 (the day's budget is spent)

## Free Tier

- **Without a key:** $0.10 a day, about 100 searches, shared by everyone behind the same IP address
- **With the free key:** $1 a day, about 1,000 searches
- Looking up one work by DOI or W-id costs nothing

Get the free key before you search regularly.

## Get a Key (30 seconds)

1. Sign up: https://openalex.org/signup
2. Copy the key: https://openalex.org/settings/api-key

## Configure

```bash
export OPENALEX_API_KEY="your_key_here"
```

## Verify

```bash
curl -s "https://api.openalex.org/works?search=attention+is+all+you+need&api_key=$OPENALEX_API_KEY" \
  | head -c 500
```

A 200 response with JSON results means the key is live.

## Pricing Beyond Free Tier

Past the free daily budget OpenAlex sells prepaid usage and annual plans. See https://openalex.org/pricing for current rates.

## Skill Behavior

`oma scholar` reads only the process environment:

1. `OPENALEX_API_KEY` set -> sent as `api_key`
2. Not set -> anonymous calls
3. On 403/429 -> stop enrichment, tell the user to set the key, leave fields omitted (anti-fabrication)

## Privacy

- The key is sent to OpenAlex servers as a query parameter
- No source paper content is sent to OpenAlex; only title/author search strings
- OpenAlex is operated by OurResearch (a non-profit); see their privacy policy at https://openalex.org/
