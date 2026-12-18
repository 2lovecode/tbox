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
    id: 'video',
    name: '视频工具集',
    description: 'FFmpeg 多格式视频转换压制与全格式本地视频播放器。',
    icon: 'fas fa-film',
    gradient: 'linear-gradient(135deg, #f72585, #4361ee)',
    members: [
      { toolId: 2, route: '/video-converter', label: '格式转换', icon: 'fas fa-video' },
      { toolId: 37, route: '/video-player', label: '视频播放器', icon: 'fas fa-circle-play' },
    ],
  },
  {
    id: 'image',
    name: '图片工具集',
    description: '图片压缩优化、格式转换、Base64 互转与图片信息查看。',
    icon: 'fas fa-images',
    gradient: 'linear-gradient(135deg, #4361ee, #9b5de5)',
    members: [
      { toolId: 1, route: '/image-compression', label: '图片压缩', icon: 'fas fa-compress-arrows-alt' },
      { toolId: 25, route: '/image-tools', label: '格式与Base64', icon: 'fas fa-image' },
    ],
  },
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
    id: 'data-format',
    name: '数据格式工具集',
    description: 'XML、YAML、CSV 格式化、校验、统计与 JSON 互转。',
    icon: 'fas fa-table-list',
    gradient: 'linear-gradient(135deg, #2a9d8f, #00bbf9)',
    members: [
      { toolId: 20, route: '/xml-tools', label: 'XML工具', icon: 'fas fa-code' },
      { toolId: 21, route: '/yaml-tools', label: 'YAML工具', icon: 'fas fa-file-code' },
      { toolId: 26, route: '/csv-tools', label: 'CSV工具', icon: 'fas fa-file-csv' },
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
  {
    id: 'crypto',
    name: '加密与安全工具集',
    description: 'MD5/SHA 哈希摘要、SM2/SM3/SM4 国密加解密与 JWT 令牌解析验签。',
    icon: 'fas fa-shield-halved',
    gradient: 'linear-gradient(135deg, #7b2cbf, #e63946)',
    members: [
      { toolId: 11, route: '/hash-generator', label: '哈希生成', icon: 'fas fa-hashtag' },
      { toolId: 22, route: '/gm-crypto', label: '国密算法', icon: 'fas fa-lock' },
      { toolId: 14, route: '/jwt-tool', label: 'JWT工具', icon: 'fas fa-key' },
    ],
  },
  {
    id: 'text-code',
    name: '文本与代码工具集',
    description: '文本对比/去重/排序、正则实时测试、日志过滤统计与多语言代码格式化。',
    icon: 'fas fa-font',
    gradient: 'linear-gradient(135deg, #7209b7, #4361ee)',
    members: [
      { toolId: 18, route: '/text-tools', label: '文本处理', icon: 'fas fa-font' },
      { toolId: 15, route: '/regex-tester', label: '正则测试', icon: 'fas fa-asterisk' },
      { toolId: 27, route: '/log-analyzer', label: '日志分析', icon: 'fas fa-file-lines' },
      { toolId: 6, route: '/code-formatter', label: '代码格式化', icon: 'fas fa-code' },
    ],
  },
  {
    id: 'database',
    name: '数据库工具集',
    description: 'SQL 格式化/压缩/转义与 MySQL、PostgreSQL、SQLite 连接测试。',
    icon: 'fas fa-database',
    gradient: 'linear-gradient(135deg, #1d3557, #00b4d8)',
    members: [
      { toolId: 23, route: '/sql-tools', label: 'SQL工具', icon: 'fas fa-database' },
      { toolId: 24, route: '/database-tools', label: '数据库连接', icon: 'fas fa-server' },
    ],
  },
  {
    id: 'time',
    name: '时间与调度工具集',
    description: 'Unix 时间戳与日期时间互转、Cron 表达式构建、验证与自然语言解释。',
    icon: 'fas fa-clock',
    gradient: 'linear-gradient(135deg, #ff9e00, #2ec4b6)',
    members: [
      { toolId: 16, route: '/timestamp-converter', label: '时间戳转换', icon: 'fas fa-clock' },
      { toolId: 31, route: '/cron-tools', label: 'Cron表达式', icon: 'fas fa-calendar-check' },
    ],
  },
  {
    id: 'network',
    name: '网络工具集',
    description: 'HTTP 接口请求调试与网络下载/上传速度及延迟测试。',
    icon: 'fas fa-network-wired',
    gradient: 'linear-gradient(135deg, #3a0ca3, #4cc9f0)',
    members: [
      { toolId: 17, route: '/http-request', label: 'HTTP请求', icon: 'fas fa-paper-plane' },
      { toolId: 8, route: '/network-speed-test', label: '网络测速', icon: 'fas fa-wifi' },
    ],
  },
  {
    id: 'geo',
    name: '坐标地理工具集',
    description: 'WGS84/GCJ02/BD09 经纬度转换、距离计算与多点地图标注可视化。',
    icon: 'fas fa-globe',
    gradient: 'linear-gradient(135deg, #4361ee, #f72585)',
    members: [
      { toolId: 35, route: '/coordinate-tools', label: '坐标距离', icon: 'fas fa-globe' },
      { toolId: 36, route: '/coordinate-visualizer', label: '坐标可视化', icon: 'fas fa-map-marked-alt' },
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
