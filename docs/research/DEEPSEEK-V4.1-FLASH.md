# DeepSeek-V4.1-Flash — model facts and local feasibility record

**Review date:** 2026-12-19
**Classification:** External model research; not an MNA-supported runtime claim
**Owner:** MNA Studio
**Status:** Architecture facts checked against the linked public sources; local execution remains unverified

## 1. Version-pinned sources

- [Hugging Face model card at revision 4dd75a8b448d95ae8e284d5c5a1e4b8808bd583b](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash/blob/4dd75a8b448d95ae8e284d5c5a1e4b8808bd583b/README.md)
- [Current Instruct model card](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash)
- [DeepSeek-V4.1-Flash technical report](https://arxiv.org/abs/2609.19969)
- [Official inference reference tree](https://huggingface.co/deepseek-ai/DeepSeek-V4.1-Flash/tree/main/inference)

The model-card revision is pinned above so architecture claims can be revisited against a stable snapshot. The current main branch may change; file count, checkpoint bytes and packaging must always be measured at the exact revision and artifact variant being tested.

## 2. Published architecture facts

The pinned model card and technical report describe a multimodal MoE model with these properties:

| Property | Published description | Engineering interpretation |
|---|---|---|
| Backbone parameters | 552B | Total backbone size; not the active parameter count |
| Engram parameters | 196B | Conditional memory component; do not silently merge this figure with backbone or active-per-token figures |
| Transformer layers | 40: 20-layer causal encoder + 20-layer decoder | Causal Encoder–Decoder architecture |
| Active parameters per token | 8B in prefill; 16B in decode | Sparse computation does not mean the full checkpoint has only 8B/16B of weights |
| Context | Up to 1M tokens, as published | Native model capability; effective serving context still depends on tokenizer, runtime, kernels, memory and serving configuration |
| Reasoning effort | Instruct model exposes a continuous integer setting from 1 to 100 | MNA should expose Effort only when the selected adapter/model reports this capability and validates the range |
| KV strategy | CED, cross-layer reuse in CSA2, FP4 KV cache and SWA Bounded Replay | Reduces selected compute/cache costs; does not remove storage, transfer or bandwidth constraints |

The model card reports the backbone and Engram figures as separate architectural quantities. Do not add them, compare them with the activated-per-token figure, or infer an exact weight-file size without inspecting the exact checkpoint/configuration.

The technical report describes SWA Bounded Replay as reconstructing missing SWA KV state from a recent window instead of persisting all such state. This is an architecture-level optimization, not proof that a particular local inference engine implements the same path.

## 3. What these facts do not prove

- 8B prefill / 16B decode active parameters do not imply that only that many parameter weights must be stored or fetched.
- A published 1M context capability does not prove that every runtime, quantization, backend or local machine can serve 1M context.
- FP4 KV and attention compression do not automatically quantize all model weights.
- The public inference reference is not evidence of a compatible llama.cpp/Vulkan backend.
- A checkpoint's current disk size is not a stable architecture property; it depends on revision, weight format, quantization and packaging.
- No algorithm can eliminate physical memory capacity, data-transfer latency, SSD random-I/O cost or memory-bandwidth limits.

## 4. 32GB RAM + 8GB VRAM assessment

**Current decision: research / unverified; not a supported configuration.**

The published architecture is far beyond what can be assumed to fit fully resident in a 32GB host + 8GB VRAM workstation. Expert sparsity may reduce the working set for an individual token, but MNA has no verified evidence that the complete required weight/expert set can be fetched, staged and served at interactive speed on that machine.

An engineering PoC must record:
- exact checkpoint revision, artifact variant, quantization and file checksums;
- exact runtime/backend version and supported kernel/attention path;
- resident VRAM, process RAM, mapped pages, page faults, pagefile pressure and storage I/O;
- expert cache hit/miss, transfer bandwidth, prefill/TTFT/decode throughput and p95/p99 latency;
- context sizes tested, parallel slots and failure/OOM cases;
- output quality against a fixed prompt set and reference outputs.

Do not use “DeepSeek local support”, “runs smoothly on 32GB + 8GB”, or “1M context available in MNA” in README/UI until this PoC passes a published acceptance suite.

## 5. MNA implementation implications

1. Keep the selected model's native context separate from the runtime-accepted effective context and the per-request working budget.
2. Make Effort capability-driven. For this Instruct model the published range is 1–100; other models may expose another range or no Effort control.
3. Keep local execution research independent from the general MNA context architecture. VPC retrieval/compaction cannot substitute for native long-context attention or solve weight residency.
4. Add this model only to a versioned runtime compatibility matrix after real adapter and hardware tests.
