//! 全局限长常量收敛。
//!
//! 此前同名限长常量分散在多个模块且取值不一致（`MAX_DESCRIPTION_BYTES`
//! 在 dependency_fetch.rs 为 8 MB、在 search_context.rs 为 64 KB；
//! `MAX_RESULT_MESSAGE_CHARS` 在 result_validation.rs 为 512、在
//! search_sanitize.rs 为 256），极易被误引用导致清洗口径漂移。
//! 现统一收敛到本模块，各业务模块只允许引用，不允许本地重复定义。

/// 检索路径 DESCRIPTION 响应体上限：单次请求内的 DESCRIPTION 元数据文件
/// 体积很小（通常数 KB），从严限制以防异常大响应拖慢检索流水线。
pub(crate) const MAX_DESCRIPTION_BYTES: usize = 64 * 1024;

/// 依赖解析路径的元数据响应体上限：除 DESCRIPTION 外还会拉取 Bioconductor
/// 的 `src/contrib/PACKAGES` 全量索引（可达数 MB），因此必须远大于检索路径
/// 的 DESCRIPTION 上限。二者语义不同，**不允许**合并为同一个值。
pub(crate) const MAX_DEPENDENCY_METADATA_BYTES: usize = 8 * 1024 * 1024;

/// 检索结果 `message` 字段限长（字符数），emit 清洗与脚本生成清洗共用。
/// 取 512：与前端 `utils-types.ts` 的 `MAX_STATUS_CHARS = 512` 对齐，
/// 保证后端截断后前端不会再二次截断。
pub(crate) const MAX_RESULT_MESSAGE_CHARS: usize = 512;
