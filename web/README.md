# ncm-api-site

Astro 前端，读取 `ncm-gen site-data` 的输出。数据由 `integrations/ncm-data.ts` 在 dev/build 时调用生成器并缓存到内存，不落盘。

```bash
pnpm install
pnpm dev
pnpm build
```

仓库根目录的 [贡献指南](../docs/CONTRIBUTING.md#文档站点) 有完整说明。
