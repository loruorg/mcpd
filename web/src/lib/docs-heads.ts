/**
 * The `<title>` of each documentation page, per language.
 *
 * The sidebar title ("Python") names a page to a reader who is already here. A
 * search result needs the subject as well ("Python SDK for AI agent tracing").
 * The English ones are `head` in `docs.ts`. A route or a language without an
 * entry keeps its sidebar title.
 */
import { ALL_DOCS } from './docs'
import { LANGUAGES } from './site'
import type { Locale } from './locales'

type Row = Record<Exclude<Locale, 'en'>, string>

const SDK: Row = {
  fr: 'SDK {} pour tracer vos agents IA',
  es: 'SDK de {} para trazar agentes de IA',
  zh: '{} SDK：追踪 AI 智能体',
  ja: '{} SDK：AI エージェントのトレース',
  ko: '{} SDK: AI 에이전트 추적',
  it: 'SDK {} per tracciare agenti IA',
  tr: 'Yapay zekâ ajanlarını izlemek için {} SDK',
  pt: 'SDK de {} para rastrear agentes de IA',
}

const HEADS: Record<string, Row> = {
  '/docs': {
    fr: 'Documentation : tracer et exécuter des agents IA',
    es: 'Documentación: trazar y ejecutar agentes de IA',
    zh: '文档：追踪和运行 AI 智能体',
    ja: 'ドキュメント：AI エージェントのトレースと実行',
    ko: '문서: AI 에이전트 추적과 실행',
    it: 'Documentazione: tracciare ed eseguire agenti IA',
    tr: 'Belgeler: yapay zekâ ajanlarını izleme ve çalıştırma',
    pt: 'Documentação: rastrear e executar agentes de IA',
  },
  '/docs/quickstart': {
    fr: 'Prise en main : votre première trace d’agent IA',
    es: 'Inicio rápido: tu primera traza de un agente de IA',
    zh: '快速开始：第一条 AI 智能体追踪',
    ja: 'クイックスタート：最初のエージェントトレース',
    ko: '빠른 시작: 첫 AI 에이전트 추적',
    it: 'Avvio rapido: la prima traccia di un agente IA',
    tr: 'Hızlı başlangıç: ilk ajan iziniz',
    pt: 'Início rápido: seu primeiro trace de um agente de IA',
  },
  '/docs/install': {
    fr: 'Installation avec Docker, Helm ou un seul binaire',
    es: 'Instalación con Docker, Helm o un solo binario',
    zh: '安装：Docker、Helm 或单个二进制文件',
    ja: 'インストール：Docker、Helm、単一バイナリ',
    ko: '설치: Docker, Helm 또는 단일 바이너리',
    it: 'Installazione con Docker, Helm o un solo binario',
    tr: 'Kurulum: Docker, Helm veya tek ikili dosya',
    pt: 'Instalação com Docker, Helm ou um único binário',
  },
  '/docs/concepts': {
    fr: 'Concepts : traces, spans et signaux d’un LLM',
    es: 'Conceptos: trazas, spans y señales de un LLM',
    zh: '概念：LLM 的追踪、span 与信号',
    ja: '概念：LLM のトレース、スパン、シグナル',
    ko: '개념: LLM 트레이스, 스팬, 신호',
    it: 'Concetti: tracce, span e segnali di un LLM',
    tr: 'Kavramlar: LLM izleri, span’lar ve sinyaller',
    pt: 'Conceitos: traces, spans e sinais de um LLM',
  },
  '/docs/workflows': {
    fr: 'Workflows durables pour agents IA',
    es: 'Workflows duraderos para agentes de IA',
    zh: 'AI 智能体的持久化工作流',
    ja: 'AI エージェントの耐久ワークフロー',
    ko: 'AI 에이전트를 위한 내구성 워크플로',
    it: 'Workflow durevoli per agenti IA',
    tr: 'Yapay zekâ ajanları için kalıcı iş akışları',
    pt: 'Workflows duráveis para agentes de IA',
  },
  '/docs/workers': {
    fr: 'Workers de workflow : baux et heartbeats',
    es: 'Workers de workflow: concesiones y heartbeats',
    zh: '工作流 Worker：租约与心跳',
    ja: 'ワークフローのワーカー：リースとハートビート',
    ko: '워크플로 워커: 리스와 하트비트',
    it: 'Worker dei workflow: lease e heartbeat',
    tr: 'İş akışı worker’ları: kiralama ve heartbeat',
    pt: 'Workers de workflow: leases e heartbeats',
  },
  '/docs/opentelemetry': {
    fr: 'OpenTelemetry pour les traces LLM',
    es: 'OpenTelemetry para trazas de LLM',
    zh: '用 OpenTelemetry 接收 LLM 追踪',
    ja: 'OpenTelemetry で LLM トレースを受信',
    ko: 'OpenTelemetry로 LLM 트레이스 수집',
    it: 'OpenTelemetry per le tracce LLM',
    tr: 'LLM izleri için OpenTelemetry',
    pt: 'OpenTelemetry para traces de LLM',
  },
  '/docs/cost': {
    fr: 'Suivi des coûts LLM : le prix de chaque appel',
    es: 'Seguimiento de costes de LLM: el precio de cada llamada',
    zh: 'LLM 成本追踪：每次调用如何计价',
    ja: 'LLM コストの追跡：呼び出しの価格計算',
    ko: 'LLM 비용 추적: 호출 가격 계산',
    it: 'Costi LLM: il prezzo di ogni chiamata',
    tr: 'LLM maliyet takibi: her çağrının fiyatı',
    pt: 'Custos de LLM: o preço de cada chamada',
  },
  '/docs/prompts': {
    fr: 'Versions de prompts, étiquettes et retour arrière',
    es: 'Versiones de prompts, etiquetas y vuelta atrás',
    zh: '提示词版本管理、标签与回滚',
    ja: 'プロンプトのバージョン管理とロールバック',
    ko: '프롬프트 버전 관리, 레이블, 롤백',
    it: 'Versioni dei prompt, etichette e rollback',
    tr: 'İstem sürümleri, etiketler ve geri alma',
    pt: 'Versões de prompts, rótulos e rollback',
  },
  '/docs/testing': {
    fr: 'Tests de régression pour agents IA',
    es: 'Pruebas de regresión para agentes de IA',
    zh: 'AI 智能体的回归测试',
    ja: 'AI エージェントの回帰テスト',
    ko: 'AI 에이전트 회귀 테스트',
    it: 'Test di regressione per agenti IA',
    tr: 'Yapay zekâ ajanları için regresyon testi',
    pt: 'Testes de regressão para agentes de IA',
  },
  '/docs/experiments': {
    fr: 'Expériences LLM : comparer deux versions',
    es: 'Experimentos con LLM: comparar dos versiones',
    zh: 'LLM 实验：比较两个版本',
    ja: 'LLM の実験：2 つのバージョンを比較',
    ko: 'LLM 실험: 두 버전 비교',
    it: 'Esperimenti LLM: confrontare due versioni',
    tr: 'LLM deneyleri: iki sürümü karşılaştırma',
    pt: 'Experimentos com LLM: comparar duas versões',
  },
  '/docs/alerting': {
    fr: 'Surveillance LLM et alertes Slack ou PagerDuty',
    es: 'Monitorización de LLM y alertas en Slack',
    zh: 'LLM 监控与 Slack、PagerDuty 告警',
    ja: 'LLM の監視と Slack、PagerDuty へのアラート',
    ko: 'LLM 모니터링과 Slack, PagerDuty 알림',
    it: 'Monitoraggio LLM e avvisi su Slack o PagerDuty',
    tr: 'LLM izleme ve Slack, PagerDuty uyarıları',
    pt: 'Monitoramento de LLM e alertas no Slack',
  },
  '/docs/sampling': {
    fr: 'Échantillonnage des traces LLM',
    es: 'Muestreo de trazas de LLM',
    zh: 'LLM 追踪采样：采样率与完整度',
    ja: 'LLM トレースのサンプリング',
    ko: 'LLM 트레이스 샘플링',
    it: 'Campionamento delle tracce LLM',
    tr: 'LLM izlerini örnekleme',
    pt: 'Amostragem de traces de LLM',
  },
  '/docs/privacy': {
    fr: 'Masquer les données personnelles des traces LLM',
    es: 'Ocultar datos personales en trazas de LLM',
    zh: 'LLM 追踪的个人数据脱敏与保留',
    ja: 'LLM トレースの個人情報マスキングと保持',
    ko: 'LLM 트레이스의 개인정보 마스킹과 보존',
    it: 'Oscurare i dati personali nelle tracce LLM',
    tr: 'LLM izlerinde kişisel verileri maskeleme',
    pt: 'Ocultar dados pessoais em traces de LLM',
  },
  '/docs/aspects': {
    fr: "Notes d'aspect : une phrase par exécution",
    es: 'Notas de aspecto: una frase por ejecución',
    zh: '方面注释：每次运行一句话',
    ja: '観点ノート：実行ごとに一文',
    ko: '관점 노트: 실행마다 한 문장',
    it: 'Note di aspetto: una frase per esecuzione',
    tr: 'Yön notları: her çalıştırma için bir cümle',
    pt: 'Notas de aspecto: uma frase por execução',
  },
  '/docs/configuration': {
    fr: 'Configuration : options et variables',
    es: 'Configuración: opciones y variables',
    zh: '配置：全部参数与环境变量',
    ja: '設定：すべてのフラグと環境変数',
    ko: '설정: 모든 플래그와 환경 변수',
    it: 'Configurazione: opzioni e variabili',
    tr: 'Yapılandırma: tüm bayraklar ve değişkenler',
    pt: 'Configuração: opções e variáveis',
  },
  '/deploy': {
    fr: 'Déployer sur Docker et Kubernetes avec Helm',
    es: 'Desplegar en Docker y Kubernetes con Helm',
    zh: '使用 Docker 和 Helm 部署到 Kubernetes',
    ja: 'Docker と Kubernetes（Helm）へのデプロイ',
    ko: 'Docker와 Kubernetes(Helm)에 배포',
    it: 'Installare su Docker e Kubernetes con Helm',
    tr: 'Docker ve Helm ile Kubernetes’e dağıtım',
    pt: 'Implantar no Docker e no Kubernetes com Helm',
  },
}

/** The `<title>` for a documentation route, or undefined when it has none of its own. */
export function docHead(route: string, locale: Locale): string | undefined {
  if (locale === 'en') return ALL_DOCS.find((d) => d.href === route)?.head
  const language = LANGUAGES.find((l) => route === `/docs/sdks/${l.id}`)
  return language ? SDK[locale].replace('{}', language.label) : HEADS[route]?.[locale]
}
