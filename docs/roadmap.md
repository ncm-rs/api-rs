# 路线图

尚未实现的能力：

- 登录流程（二维码、手机号/邮箱）
- 易盾 Web r=1 / Android r=5 provider；`Random` 仅用于只判非空的接口
- 媒体上传 / NOS 直传
- HTTP server 的完整错误映射、认证与管理接口
- FFI facade 由文档生成；Kotlin/Swift 绑定的 CI
- 全量接口覆盖。迁移基准是 api-enhanced 固定提交的 459 个 `module/*.js`，包含单请求接口和多步业务模块。[上游模块目录](https://github.com/NeteaseCloudMusicApiEnhanced/api-enhanced/tree/36b89371d093e687a8dd6c7181368b080181ecce/module)
