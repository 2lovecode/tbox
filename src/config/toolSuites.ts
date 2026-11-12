// 工具集：把同类工具在工具箱列表聚合为一张卡片（仅展示层，不改 SQLite 工具 id）。
// 成员保留各自路由，Spotlight / Agent 仍可直达；成员页顶部由 ToolSuiteNav 提供切换。

export interface ToolSuiteMember {
  toolId: number;
  route: string;
  label: string;
  icon: string;
}

export interface ToolSuite {
  id: string;
  name: string;
  description: string;
  icon: string;
  gradient: string;
  members: ToolSuiteMember[];
}

export const TOOL_SUITES: ToolSuite[] = [
  {
    id: 'json',
    name: 'JSON工具集',
    description: 'JSON 美化/压缩/转义、转实体类、差异对比、转 Query 参数。',
    icon: 'fas fa-code',
    gradient: 'linear-gradient(135deg, #06ffa5, #00d4ff)',
    members: [
      { toolId: 9, route: '/json-tool', label: 'JSON处理', icon: 'fas fa-magic' },
      { toolId: 12, route: '/json-to-entity', label: '转实体类', icon: 'fas fa-file-code' },
      { toolId: 13, route: '/json-diff', label: 'JSON对比', icon: 'fas fa-not-equal' },
      { toolId: 34, route: '/json-to-query', label: '转Query参数', icon: 'fas fa-link' },
    ],
  },
  {
    id: 'encoding',
    name: '编码工具集',
    description: 'URL、Unicode、Base64/58/62、字符集检测与转换、HTML 实体、Punycode。',
    icon: 'fas fa-exchange-alt',
    gradient: 'linear-gradient(135deg, #ffd60a, #ff9500)',
    members: [
      { toolId: 19, route: '/encoding-tools', label: '编码转换', icon: 'fas fa-exchange-alt' },
      { toolId: 10, route: '/base64-tool', label: 'Base64', icon: 'fas fa-file-code' },
      { toolId: 33, route: '/charset-tools', label: '字符编码', icon: 'fas fa-language' },
    ],
  },
];

const suiteByToolId = new Map<number, ToolSuite>();
const suiteByRoute = new Map<string, ToolSuite>();
for (const suite of TOOL_SUITES) {
  for (const m of suite.members) {
    suiteByToolId.set(m.toolId, suite);
    suiteByRoute.set(m.route, suite);
  }
}

export function suiteForToolId(toolId: number): ToolSuite | undefined {
  return suiteByToolId.get(toolId);
}

export function suiteForRoute(path: string): ToolSuite | undefined {
  return suiteByRoute.get(path);
}
