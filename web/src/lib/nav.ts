import spec from 'virtual:ncm/spec';
import { url } from './url';

export const apiNav = [
  { title: '接口索引', href: url('/api/'), depth: 0, group: false },
  ...spec.categories.map((category: any) => ({
    title: category.name,
    href: url(`/api/${category.name}/`),
    depth: 1,
    group: false,
  })),
  { title: '枚举', href: url('/api/enums/'), depth: 0, group: false },
  { title: '结构', href: url('/api/structs/'), depth: 0, group: false },
];
