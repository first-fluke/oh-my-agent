# Calls to Language Models

How slow the calls are, how many tokens they use, why they fail. Prompt versions, evaluations, and quality scores stay with Langfuse, Arize Phoenix, LangSmith, or Braintrust.

## 1. Names

Source: release `v0.1.0` of `open-telemetry/semantic-conventions-genai`; the names below are the same at commit `56cac97` (2026-12-24). All of `gen_ai.*` is in **Development**: names change between releases. Pin the instrumentation library, and base no production SLO on them (`../standards.md` §3).

| Question | Span attribute | Metric |
|---|---|---|
| Provider, model, operation | `gen_ai.provider.name`, `gen_ai.request.model`, `gen_ai.response.model`, `gen_ai.operation.name` | the same names as labels |
| How slow | duration of the span; in a stream `gen_ai.response.time_to_first_chunk` | `gen_ai.client.inference.duration`, `gen_ai.client.inference.time_to_first_chunk` |
| How many tokens | `gen_ai.usage.input_tokens`, `gen_ai.usage.output_tokens` | `gen_ai.client.inference.usage.input_tokens`, `gen_ai.client.inference.usage.output_tokens` |
| Of these: cached, for reasoning | `gen_ai.usage.cache_read.input_tokens`, `gen_ai.usage.reasoning.output_tokens` | `gen_ai.client.inference.usage.cache_read.input_tokens`, `gen_ai.client.inference.usage.reasoning.output_tokens` |
| Why it failed or stopped | `error.type`; `gen_ai.response.finish_reasons` (`length`: cut off) | label `error.type` of the duration |
| Which tool, which agent | `gen_ai.tool.name`, `gen_ai.agent.name` | `gen_ai.execute_tool.duration`, `gen_ai.invoke_agent.duration` |
| Which conversation | `gen_ai.conversation.id` | never a label |

Before you write a dashboard or an alert, look at one test call with the `debug` exporter (`verbosity: detailed`). Which names arrive? Some libraries still send the older `gen_ai.client.token.usage` and `gen_ai.client.operation.duration`. And is any text of the prompt in it (§3)?

## 2. Reading the Numbers

- Take totals from the token counters: sampling drops spans, and the span of an agent repeats the tokens of its model calls. If only spans have tokens, sum one kind (`gen_ai.operation.name` is `chat`, `generate_content`, or `text_completion`).
- Cached and reasoning tokens are part of the input and output tokens. Do not add them.
- No attribute holds money. Cost is tokens × price of the model, cached tokens at their own price; keep the price list in git, with its date.
- Duration and time to first chunk include automatic retries, so a rate limit (429) looks like a slow call. The spans of the HTTP client show each attempt.
- The recommended histogram limits end after about a minute. For longer answers, add limits with a View (`metrics.md` §2.2).

## 3. Prompts and Answers Are Personal Data

People write names, illnesses, and passwords into a prompt. By default, do not record prompts, answers, system instructions, tool arguments and results, or retrieved documents.

| Library | Records them by default | Setting |
|---|---|---|
| OpenTelemetry | no | leave `OTEL_INSTRUMENTATION_GENAI_CAPTURE_CONTENT` (older: `OTEL_INSTRUMENTATION_GENAI_CAPTURE_MESSAGE_CONTENT`) unset |
| OpenLLMetry | yes | `TRACELOOP_TRACE_CONTENT=false` |
| OpenInference | yes | `OPENINFERENCE_HIDE_INPUTS=true`, `OPENINFERENCE_HIDE_OUTPUTS=true`, `OPENINFERENCE_HIDE_EMBEDDINGS_TEXT=true` |
| Vercel AI SDK | yes | `telemetry: { recordInputs: false, recordOutputs: false }` in each call |

- Safety net in the Collector: the allowlist of `privacy.md` §6.4 removes every attribute that it does not name. Add the span attributes of §1, never the contents. The libraries also send events, so the logs pipeline needs it too.
- If someone must read contents, store them apart, with their own access rights and a deletion date, and put only the reference on the span (`gen_ai.input.messages_ref`, `gen_ai.output.messages_ref`).
- A hosted model belongs to another company: send it no `traceparent` and no baggage (`../boundaries/cross-application.md` §9).
