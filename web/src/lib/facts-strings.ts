/**
 * The key facts and the questions of `facts.ts`, in each language.
 *
 * `{free}`, `{pro}`, `{proEvents}`, `{more}` and `{scale}` are the numbers of
 * the plans, which `facts.ts` fills from the file the daemon enforces. A
 * locale that leaves an entry out does not compile.
 */
import type { Locale } from './locales.ts'

type Pair = readonly [string, string]

export interface FactsText {
  /** The heading over the facts. */
  short: string
  /** The heading over the questions. */
  questions: string
  /** What it is, the price, how to start, the main difference. */
  facts: readonly [Pair, Pair, Pair, Pair]
  /** Question and answer, in the order of `MORE` in `facts.ts`. */
  faq: readonly [Pair, Pair, Pair, Pair, Pair, Pair, Pair, Pair, Pair, Pair, Pair, Pair, Pair]
}

export const FACTS_TEXT: Record<Locale, FactsText> = {
  en: {
    short: 'mcpd in short',
    questions: 'Questions',
    facts: [
      ['What it is', 'An open-source daemon for AI agents. It records every model call, tool call and retrieval, scores the runs, and runs durable workflows.'],
      ['Price', 'Free to host yourself, with every feature. Hosted at mcpd.sh: free up to {free} events a month, with no card, then Pro at {pro} a month.'],
      ['Start', 'Sign up at https://mcpd.sh/app, or run `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` and open http://localhost:4317.'],
      ['Main difference', 'One Rust binary with its storage built in. It receives OpenTelemetry from any framework and language, and no model call passes through it.'],
    ],
    faq: [
      ['What is mcpd?', 'An open-source daemon for AI agents. It records each run with its prompts, answers, latency and cost, scores it, and runs durable workflows whose steps are your own code.'],
      ['Who is it for?', 'Teams that ship agents and need to know why a run went wrong, what it cost, and whether a new version is better. One person can run it on a laptop, and the same binary serves a company.'],
      ['Which frameworks and languages does it work with?', 'Any that send OpenTelemetry. mcpd reads the OpenTelemetry and OpenInference conventions for model calls, and it accepts Zipkin and Jaeger. There are SDKs for TypeScript, Python, Rust, Go, Kotlin and Elixir.'],
      ['Do my model calls go through mcpd?', 'No. mcpd is not a gateway or a proxy. Your agent calls its model as before and sends mcpd a record of what happened. When mcpd is down, your agent keeps working.'],
      ['What does it cost?', 'Hosting it yourself is free. The hosted version is free up to {free} events a month, with no card. Pro costs {pro} a month for {proEvents} events and {more} for each million more. Scale costs {scale} and adds single sign-on, SCIM and the audit log.'],
      ['What is an event?', 'One stored span, log line, metric point, score, feedback record or aspect note. A durable run is one event and each attempt of a step is one event. Waits, timers and the metrics mcpd derives are free.'],
      ['Can I host it myself?', 'Yes. It is one static binary or one container, with a Helm chart for Kubernetes. It stores in SQLite, Postgres or ClickHouse. Every feature is in it, with no licence key and no telemetry.'],
      ['What is a durable workflow?', 'A run whose progress mcpd stores. Your workers claim one step at a time and run it in your own process. Retries, timers and waits survive a crash or a deploy, so a run can wait a week for an approval.'],
      ['How does it evaluate runs?', 'With built-in scorers, your own scorers, or a model as the judge, on live runs or on a dataset. Experiments compare two versions with confidence intervals, and a CI job can fail on a regression.'],
      ['Does it send alerts?', 'Yes. Monitors watch error rate, latency, cost, scores or any metric, and tell Slack, PagerDuty, email or a webhook.'],
      ['What happens to secrets in a prompt?', 'mcpd redacts known keys, tokens and private keys before it stores anything. You can add your own rules, set how long data stays, and erase the data of one person.'],
      ['Can my coding agent use it?', 'Yes. The MCP server gives Claude Code, Cursor and other agents read-only tools to find a failed run and read its steps, prompts and scores. The guide for agents runs from a shell, sign-up included.'],
      ['How does it differ from Langfuse and LangSmith?', 'All three trace and evaluate agents. mcpd is one process to host, runs durable workflows, and has single sign-on, SCIM and the audit log in its open-source version. The comparisons give prices, limits, and when the other tool is the better choice.'],
    ],
  },
  fr: {
    short: 'mcpd en bref',
    questions: 'Questions',
    facts: [
      ['Ce que c’est', 'Un daemon open source pour les agents IA. Il enregistre chaque appel au modèle, chaque appel d’outil et chaque recherche, note les exécutions et exécute des workflows durables.'],
      ['Prix', 'Gratuit si vous l’hébergez, avec toutes les fonctions. Hébergé sur mcpd.sh : gratuit jusqu’à {free} événements par mois, sans carte, puis Pro à {pro} par mois.'],
      ['Démarrer', 'Inscrivez-vous sur https://mcpd.sh/app, ou lancez `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` et ouvrez http://localhost:4317.'],
      ['Différence principale', 'Un seul binaire Rust, stockage compris. Il reçoit OpenTelemetry de tout framework et de tout langage, et aucun appel au modèle ne passe par lui.'],
    ],
    faq: [
      ['Qu’est-ce que mcpd ?', 'Un daemon open source pour les agents IA. Il enregistre chaque exécution avec ses prompts, ses réponses, sa latence et son coût, la note, et exécute des workflows durables dont les étapes sont votre propre code.'],
      ['À qui s’adresse-t-il ?', 'Aux équipes qui livrent des agents et doivent savoir pourquoi une exécution a échoué, ce qu’elle a coûté et si une nouvelle version est meilleure. Une personne peut le lancer sur un portable, et le même binaire sert une entreprise.'],
      ['Avec quels frameworks et langages fonctionne-t-il ?', 'Tous ceux qui envoient OpenTelemetry. mcpd lit les conventions OpenTelemetry et OpenInference pour les appels aux modèles, et accepte Zipkin et Jaeger. Il existe des SDK pour TypeScript, Python, Rust, Go, Kotlin et Elixir.'],
      ['Mes appels au modèle passent-ils par mcpd ?', 'Non. mcpd n’est ni une passerelle ni un proxy. Votre agent appelle son modèle comme avant et envoie à mcpd la trace de ce qui s’est passé. Si mcpd est arrêté, votre agent continue de fonctionner.'],
      ['Combien coûte-t-il ?', 'L’héberger vous-même est gratuit. La version hébergée est gratuite jusqu’à {free} événements par mois, sans carte. Pro coûte {pro} par mois pour {proEvents} événements, puis {more} par million supplémentaire. Scale coûte {scale} et ajoute l’authentification unique, SCIM et le journal d’audit.'],
      ['Qu’est-ce qu’un événement ?', 'Un span, une ligne de log, un point de métrique, un score, un feedback ou une note d’aspect stockés. Une exécution durable compte pour un événement, et chaque tentative d’une étape aussi. Les attentes, les timers et les métriques que mcpd calcule sont gratuits.'],
      ['Puis-je l’héberger moi-même ?', 'Oui. C’est un binaire statique ou un conteneur, avec un chart Helm pour Kubernetes. Il stocke dans SQLite, Postgres ou ClickHouse. Toutes les fonctions y sont, sans clé de licence ni télémétrie.'],
      ['Qu’est-ce qu’un workflow durable ?', 'Une exécution dont mcpd stocke l’avancement. Vos workers réclament une étape à la fois et l’exécutent dans votre propre processus. Les nouvelles tentatives, les timers et les attentes survivent à un crash ou à un déploiement : une exécution peut attendre une approbation pendant une semaine.'],
      ['Comment évalue-t-il les exécutions ?', 'Avec des scorers intégrés, vos propres scorers ou un modèle comme juge, sur les exécutions réelles ou sur un jeu de données. Les expériences comparent deux versions avec des intervalles de confiance, et une tâche de CI peut échouer sur une régression.'],
      ['Envoie-t-il des alertes ?', 'Oui. Les moniteurs surveillent le taux d’erreur, la latence, le coût, les scores ou toute métrique, et préviennent Slack, PagerDuty, un e-mail ou un webhook.'],
      ['Que deviennent les secrets présents dans un prompt ?', 'mcpd masque les clés, les tokens et les clés privées connus avant de stocker quoi que ce soit. Vous pouvez ajouter vos règles, fixer la durée de conservation et effacer les données d’une personne.'],
      ['Mon agent de code peut-il l’utiliser ?', 'Oui. Le serveur MCP donne à Claude Code, à Cursor et à d’autres agents des outils en lecture seule pour trouver une exécution en échec et lire ses étapes, ses prompts et ses scores. Le guide pour agents se suit depuis un shell, inscription comprise.'],
      ['En quoi diffère-t-il de Langfuse et de LangSmith ?', 'Les trois tracent et évaluent des agents. mcpd est un seul processus à héberger, exécute des workflows durables et inclut l’authentification unique, SCIM et le journal d’audit dans sa version open source. Les comparaisons donnent les prix, les limites et les cas où l’autre outil convient mieux.'],
    ],
  },
  es: {
    short: 'mcpd en resumen',
    questions: 'Preguntas',
    facts: [
      ['Qué es', 'Un daemon de código abierto para agentes de IA. Registra cada llamada al modelo, cada llamada a herramienta y cada recuperación, puntúa las ejecuciones y ejecuta workflows duraderos.'],
      ['Precio', 'Gratis si lo alojas tú, con todas las funciones. Alojado en mcpd.sh: gratis hasta {free} eventos al mes, sin tarjeta, y después Pro por {pro} al mes.'],
      ['Empezar', 'Regístrate en https://mcpd.sh/app, o ejecuta `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` y abre http://localhost:4317.'],
      ['Diferencia principal', 'Un solo binario de Rust con el almacenamiento incluido. Recibe OpenTelemetry de cualquier framework y lenguaje, y ninguna llamada al modelo pasa por él.'],
    ],
    faq: [
      ['¿Qué es mcpd?', 'Un daemon de código abierto para agentes de IA. Registra cada ejecución con sus prompts, respuestas, latencia y coste, la puntúa y ejecuta workflows duraderos cuyos pasos son tu propio código.'],
      ['¿Para quién es?', 'Para equipos que publican agentes y necesitan saber por qué falló una ejecución, cuánto costó y si una versión nueva es mejor. Una persona puede usarlo en un portátil, y el mismo binario sirve a una empresa.'],
      ['¿Con qué frameworks y lenguajes funciona?', 'Con cualquiera que envíe OpenTelemetry. mcpd lee las convenciones de OpenTelemetry y de OpenInference para las llamadas a modelos, y acepta Zipkin y Jaeger. Hay SDK para TypeScript, Python, Rust, Go, Kotlin y Elixir.'],
      ['¿Mis llamadas al modelo pasan por mcpd?', 'No. mcpd no es una pasarela ni un proxy. Tu agente llama a su modelo como antes y envía a mcpd un registro de lo que pasó. Si mcpd se cae, tu agente sigue funcionando.'],
      ['¿Cuánto cuesta?', 'Alojarlo tú es gratis. La versión alojada es gratis hasta {free} eventos al mes, sin tarjeta. Pro cuesta {pro} al mes por {proEvents} eventos y {more} por cada millón más. Scale cuesta {scale} y añade inicio de sesión único, SCIM y el registro de auditoría.'],
      ['¿Qué es un evento?', 'Un span, una línea de log, un punto de métrica, una puntuación, un feedback o una nota de aspecto que se guarda. Una ejecución duradera es un evento, y cada intento de un paso es otro. Las esperas, los temporizadores y las métricas que calcula mcpd son gratis.'],
      ['¿Puedo alojarlo yo?', 'Sí. Es un binario estático o un contenedor, con un chart de Helm para Kubernetes. Guarda en SQLite, Postgres o ClickHouse. Tiene todas las funciones, sin clave de licencia ni telemetría.'],
      ['¿Qué es un workflow duradero?', 'Una ejecución cuyo avance guarda mcpd. Tus workers reclaman un paso cada vez y lo ejecutan en tu propio proceso. Los reintentos, los temporizadores y las esperas sobreviven a una caída o a un despliegue, así que una ejecución puede esperar una semana a que alguien la apruebe.'],
      ['¿Cómo evalúa las ejecuciones?', 'Con evaluadores incluidos, con los tuyos o con un modelo como juez, sobre ejecuciones reales o sobre un conjunto de datos. Los experimentos comparan dos versiones con intervalos de confianza, y un trabajo de CI puede fallar si hay una regresión.'],
      ['¿Envía alertas?', 'Sí. Los monitores vigilan la tasa de errores, la latencia, el coste, las puntuaciones o cualquier métrica, y avisan por Slack, PagerDuty, correo o webhook.'],
      ['¿Qué pasa con los secretos de un prompt?', 'mcpd oculta las claves, los tokens y las claves privadas conocidas antes de guardar nada. Puedes añadir tus reglas, fijar cuánto tiempo se guardan los datos y borrar los de una persona.'],
      ['¿Puede usarlo mi agente de código?', 'Sí. El servidor MCP da a Claude Code, Cursor y otros agentes herramientas de solo lectura para encontrar una ejecución fallida y leer sus pasos, prompts y puntuaciones. La guía para agentes se sigue desde una terminal, registro incluido.'],
      ['¿En qué se diferencia de Langfuse y LangSmith?', 'Los tres trazan y evalúan agentes. mcpd es un solo proceso que alojar, ejecuta workflows duraderos e incluye inicio de sesión único, SCIM y registro de auditoría en su versión de código abierto. Las comparativas dan precios, límites y cuándo conviene más la otra herramienta.'],
    ],
  },
  zh: {
    short: 'mcpd 概要',
    questions: '常见问题',
    facts: [
      ['是什么', '面向 AI 智能体的开源守护进程。它记录每次模型调用、工具调用和检索，为运行评分，并执行持久化工作流。'],
      ['价格', '自托管免费，包含所有功能。mcpd.sh 托管版每月 {free} 个事件以内免费，无需绑卡，之后 Pro 每月 {pro}。'],
      ['开始', '在 https://mcpd.sh/app 注册，或运行 `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` 并打开 http://localhost:4317。'],
      ['主要区别', '一个内置存储的 Rust 二进制文件。它接收任何框架和语言的 OpenTelemetry，模型调用不会经过它。'],
    ],
    faq: [
      ['mcpd 是什么？', '面向 AI 智能体的开源守护进程。它记录每次运行的提示词、回答、延迟和成本，为运行评分，并执行持久化工作流，其中的步骤就是你自己的代码。'],
      ['适合谁使用？', '适合发布智能体的团队：他们需要知道某次运行为什么出错、花了多少钱、新版本是否更好。一个人可以在笔记本上运行，同一个二进制文件也能服务整个公司。'],
      ['支持哪些框架和语言？', '任何能发送 OpenTelemetry 的框架和语言。mcpd 读取 OpenTelemetry 和 OpenInference 的模型调用约定，也接受 Zipkin 和 Jaeger。SDK 支持 TypeScript、Python、Rust、Go、Kotlin 和 Elixir。'],
      ['我的模型调用会经过 mcpd 吗？', '不会。mcpd 不是网关，也不是代理。你的智能体照常调用模型，再把发生的事情记录发送给 mcpd。mcpd 停止时，你的智能体继续工作。'],
      ['费用是多少？', '自托管免费。托管版每月 {free} 个事件以内免费，无需绑卡。Pro 每月 {pro}，包含 {proEvents} 个事件，超出部分每百万个 {more}。Scale 每月 {scale}，增加单点登录、SCIM 和审计日志。'],
      ['什么是一个事件？', '存储的一个 span、一行日志、一个指标点、一条评分、一条反馈或一条方面笔记。一次持久化运行算一个事件，步骤的每次尝试也算一个事件。等待、定时器和 mcpd 推导的指标免费。'],
      ['可以自托管吗？', '可以。它是一个静态二进制文件或一个容器，并提供 Kubernetes 的 Helm chart。数据存储在 SQLite、Postgres 或 ClickHouse 中。所有功能都在其中，没有许可证密钥，也没有遥测。'],
      ['什么是持久化工作流？', '由 mcpd 保存进度的运行。你的 worker 每次领取一个步骤，并在你自己的进程中执行。重试、定时器和等待在崩溃或部署后仍然有效，因此一次运行可以等待审批一周。'],
      ['如何评估运行？', '使用内置评分器、你自己的评分器，或以模型为评判者，对线上运行或数据集评分。实验用置信区间比较两个版本，出现退化时 CI 任务可以失败。'],
      ['会发送告警吗？', '会。监控关注错误率、延迟、成本、评分或任何指标，并通过 Slack、PagerDuty、邮件或 webhook 通知你。'],
      ['提示词中的密钥如何处理？', 'mcpd 在存储之前会抹去已知的密钥、令牌和私钥。你可以添加自己的规则，设置数据保留时长，并删除某个人的数据。'],
      ['我的编码智能体可以使用它吗？', '可以。MCP 服务器为 Claude Code、Cursor 等智能体提供只读工具，用来找到失败的运行并读取其步骤、提示词和评分。面向智能体的指南可以在 shell 中完成，包括注册。'],
      ['与 Langfuse 和 LangSmith 有什么不同？', '三者都能追踪和评估智能体。mcpd 只需托管一个进程，能执行持久化工作流，开源版本就包含单点登录、SCIM 和审计日志。对比页面列出价格、限制，以及何时另一个工具更合适。'],
    ],
  },
  ja: {
    short: 'mcpd の要点',
    questions: 'よくある質問',
    facts: [
      ['概要', 'AI エージェント向けのオープンソースのデーモンです。モデル呼び出し、ツール呼び出し、検索をすべて記録し、実行を採点し、耐久ワークフローを動かします。'],
      ['料金', '自分でホストすれば全機能が無料です。mcpd.sh のホスト版は月 {free} イベントまでカード不要で無料、その先は Pro が月 {pro} です。'],
      ['始め方', 'https://mcpd.sh/app で登録するか、`docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` を実行して http://localhost:4317 を開きます。'],
      ['主な違い', 'ストレージを内蔵した Rust のバイナリ 1 つです。どのフレームワークや言語の OpenTelemetry も受け取り、モデル呼び出しは mcpd を通りません。'],
    ],
    faq: [
      ['mcpd とは何ですか？', 'AI エージェント向けのオープンソースのデーモンです。実行ごとにプロンプト、回答、レイテンシ、コストを記録して採点し、ステップが自分のコードである耐久ワークフローを動かします。'],
      ['誰のためのものですか？', 'エージェントを公開していて、実行が失敗した理由、かかったコスト、新しいバージョンの良し悪しを知りたいチームのためのものです。1 人がノート PC で動かすことも、同じバイナリで会社全体を支えることもできます。'],
      ['どのフレームワークと言語で使えますか？', 'OpenTelemetry を送れるものならどれでも使えます。mcpd はモデル呼び出しについて OpenTelemetry と OpenInference の規約を読み、Zipkin と Jaeger も受け取ります。SDK は TypeScript、Python、Rust、Go、Kotlin、Elixir にあります。'],
      ['モデル呼び出しは mcpd を通りますか？', 'いいえ。mcpd はゲートウェイでもプロキシでもありません。エージェントは今までどおりモデルを呼び出し、起きたことの記録を mcpd に送ります。mcpd が止まっていても、エージェントは動き続けます。'],
      ['料金はいくらですか？', '自分でホストすれば無料です。ホスト版は月 {free} イベントまでカード不要で無料です。Pro は月 {pro} で {proEvents} イベントを含み、超過分は 100 万イベントごとに {more} です。Scale は月 {scale} で、シングルサインオン、SCIM、監査ログが加わります。'],
      ['イベントとは何ですか？', '保存されたスパン、ログ 1 行、メトリクスの 1 点、スコア、フィードバック、アスペクトノートのそれぞれが 1 イベントです。耐久実行は 1 イベント、ステップの試行も 1 回ごとに 1 イベントです。待ち受け、タイマー、mcpd が導くメトリクスは無料です。'],
      ['自分でホストできますか？', 'はい。静的なバイナリ 1 つ、またはコンテナ 1 つで動き、Kubernetes 用の Helm チャートもあります。保存先は SQLite、Postgres、ClickHouse です。全機能が入っていて、ライセンスキーもテレメトリもありません。'],
      ['耐久ワークフローとは何ですか？', '進み具合を mcpd が保存する実行です。ワーカーはステップを 1 つずつ受け取り、自分のプロセスで動かします。リトライ、タイマー、待ち受けはクラッシュやデプロイの後も残るので、承認を 1 週間待つこともできます。'],
      ['実行はどう評価しますか？', '組み込みのスコアラー、自作のスコアラー、または判定役のモデルで、本番の実行やデータセットを採点します。実験は 2 つのバージョンを信頼区間つきで比べ、性能が下がれば CI ジョブを失敗させられます。'],
      ['アラートは送れますか？', 'はい。モニターはエラー率、レイテンシ、コスト、スコア、任意のメトリクスを見張り、Slack、PagerDuty、メール、webhook で知らせます。'],
      ['プロンプトに含まれる秘密情報はどうなりますか？', 'mcpd は保存する前に、既知のキー、トークン、秘密鍵を伏せます。独自のルールを足し、保存期間を決め、特定の人のデータを消すこともできます。'],
      ['コーディングエージェントから使えますか？', 'はい。MCP サーバーは Claude Code や Cursor などのエージェントに読み取り専用のツールを渡し、失敗した実行を見つけてステップ、プロンプト、スコアを読めるようにします。エージェント向けの手順は、登録も含めてシェルだけで進められます。'],
      ['Langfuse や LangSmith と何が違いますか？', '3 つともエージェントのトレースと評価ができます。mcpd はホストするプロセスが 1 つで、耐久ワークフローを動かし、オープンソース版にシングルサインオン、SCIM、監査ログが入っています。比較ページには、料金、制限、別のツールの方が合う場合を載せています。'],
    ],
  },
  ko: {
    short: 'mcpd 요약',
    questions: '자주 묻는 질문',
    facts: [
      ['소개', 'AI 에이전트를 위한 오픈소스 데몬입니다. 모델 호출, 도구 호출, 검색을 모두 기록하고, 실행을 채점하고, 내구성 있는 워크플로를 실행합니다.'],
      ['가격', '직접 호스팅하면 모든 기능이 무료입니다. mcpd.sh 호스팅 버전은 한 달 {free}개 이벤트까지 카드 없이 무료이고, 그 이상은 Pro가 월 {pro}입니다.'],
      ['시작', 'https://mcpd.sh/app 에서 가입하거나, `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` 를 실행하고 http://localhost:4317 을 여십시오.'],
      ['주요 차이', '저장소가 내장된 Rust 바이너리 하나입니다. 어떤 프레임워크와 언어의 OpenTelemetry도 받으며, 모델 호출은 mcpd를 거치지 않습니다.'],
    ],
    faq: [
      ['mcpd란 무엇입니까?', 'AI 에이전트를 위한 오픈소스 데몬입니다. 실행마다 프롬프트, 답변, 지연 시간, 비용을 기록하고 채점하며, 단계가 여러분의 코드인 내구성 있는 워크플로를 실행합니다.'],
      ['누구를 위한 것입니까?', '에이전트를 배포하면서 실행이 왜 잘못됐는지, 비용이 얼마였는지, 새 버전이 더 나은지 알아야 하는 팀을 위한 것입니다. 한 사람이 노트북에서 쓸 수도 있고, 같은 바이너리로 회사 전체가 쓸 수도 있습니다.'],
      ['어떤 프레임워크와 언어에서 동작합니까?', 'OpenTelemetry를 보내는 것이면 모두 됩니다. mcpd는 모델 호출에 대해 OpenTelemetry와 OpenInference 규약을 읽고, Zipkin과 Jaeger도 받습니다. SDK는 TypeScript, Python, Rust, Go, Kotlin, Elixir용이 있습니다.'],
      ['모델 호출이 mcpd를 거칩니까?', '아닙니다. mcpd는 게이트웨이도 프록시도 아닙니다. 에이전트는 이전처럼 모델을 호출하고, 일어난 일의 기록을 mcpd로 보냅니다. mcpd가 멈춰도 에이전트는 계속 동작합니다.'],
      ['비용은 얼마입니까?', '직접 호스팅하면 무료입니다. 호스팅 버전은 한 달 {free}개 이벤트까지 카드 없이 무료입니다. Pro는 월 {pro}에 이벤트 {proEvents}개를 포함하고, 초과분은 백만 개마다 {more}입니다. Scale은 월 {scale}이고 싱글 사인온, SCIM, 감사 로그가 추가됩니다.'],
      ['이벤트란 무엇입니까?', '저장된 스팬, 로그 한 줄, 메트릭 한 점, 점수, 피드백, 측면 노트 하나하나가 이벤트입니다. 내구성 있는 실행은 이벤트 하나이고, 단계의 시도도 한 번마다 이벤트 하나입니다. 대기, 타이머, mcpd가 계산하는 메트릭은 무료입니다.'],
      ['직접 호스팅할 수 있습니까?', '예. 정적 바이너리 하나 또는 컨테이너 하나이며, Kubernetes용 Helm 차트가 있습니다. SQLite, Postgres, ClickHouse에 저장합니다. 모든 기능이 들어 있고, 라이선스 키도 텔레메트리도 없습니다.'],
      ['내구성 있는 워크플로란 무엇입니까?', 'mcpd가 진행 상황을 저장하는 실행입니다. 워커는 단계를 하나씩 받아 자신의 프로세스에서 실행합니다. 재시도, 타이머, 대기는 장애나 배포 뒤에도 유지되므로, 승인을 일주일 동안 기다릴 수도 있습니다.'],
      ['실행은 어떻게 평가합니까?', '내장 스코어러, 직접 만든 스코어러, 또는 평가 모델로 실제 실행이나 데이터셋을 채점합니다. 실험은 두 버전을 신뢰 구간으로 비교하고, 성능이 나빠지면 CI 작업을 실패시킬 수 있습니다.'],
      ['알림을 보냅니까?', '예. 모니터는 오류율, 지연 시간, 비용, 점수 또는 모든 메트릭을 지켜보다가 Slack, PagerDuty, 이메일, 웹훅으로 알립니다.'],
      ['프롬프트에 든 비밀 값은 어떻게 됩니까?', 'mcpd는 저장하기 전에 알려진 키, 토큰, 개인 키를 가립니다. 규칙을 추가하고, 데이터 보관 기간을 정하고, 한 사람의 데이터를 지울 수 있습니다.'],
      ['코딩 에이전트가 쓸 수 있습니까?', '예. MCP 서버는 Claude Code, Cursor 같은 에이전트에 읽기 전용 도구를 제공해 실패한 실행을 찾고 단계, 프롬프트, 점수를 읽게 합니다. 에이전트용 안내는 가입까지 포함해 셸에서 따라 할 수 있습니다.'],
      ['Langfuse, LangSmith와 무엇이 다릅니까?', '셋 다 에이전트를 추적하고 평가합니다. mcpd는 호스팅할 프로세스가 하나이고, 내구성 있는 워크플로를 실행하며, 오픈소스 버전에 싱글 사인온, SCIM, 감사 로그가 있습니다. 비교 페이지에는 가격, 한도, 다른 도구가 더 맞는 경우가 있습니다.'],
    ],
  },
  it: {
    short: 'mcpd in breve',
    questions: 'Domande',
    facts: [
      ['Che cos’è', 'Un daemon open source per agenti IA. Registra ogni chiamata al modello, ogni chiamata a uno strumento e ogni recupero, valuta le esecuzioni ed esegue workflow durevoli.'],
      ['Prezzo', 'Gratis se lo ospiti tu, con tutte le funzioni. Ospitato su mcpd.sh: gratis fino a {free} eventi al mese, senza carta, poi Pro a {pro} al mese.'],
      ['Inizio', 'Registrati su https://mcpd.sh/app, oppure esegui `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` e apri http://localhost:4317.'],
      ['Differenza principale', 'Un solo binario Rust con l’archiviazione incorporata. Riceve OpenTelemetry da qualsiasi framework e linguaggio, e nessuna chiamata al modello passa da lui.'],
    ],
    faq: [
      ['Che cos’è mcpd?', 'Un daemon open source per agenti IA. Registra ogni esecuzione con prompt, risposte, latenza e costo, la valuta ed esegue workflow durevoli i cui passi sono il tuo codice.'],
      ['A chi serve?', 'Ai team che pubblicano agenti e devono sapere perché un’esecuzione è fallita, quanto è costata e se una nuova versione è migliore. Una persona può usarlo su un portatile, e lo stesso binario serve un’azienda.'],
      ['Con quali framework e linguaggi funziona?', 'Con tutti quelli che inviano OpenTelemetry. mcpd legge le convenzioni OpenTelemetry e OpenInference per le chiamate ai modelli, e accetta Zipkin e Jaeger. Ci sono SDK per TypeScript, Python, Rust, Go, Kotlin ed Elixir.'],
      ['Le chiamate al modello passano da mcpd?', 'No. mcpd non è un gateway né un proxy. Il tuo agente chiama il modello come prima e invia a mcpd la registrazione di ciò che è successo. Se mcpd è fermo, il tuo agente continua a funzionare.'],
      ['Quanto costa?', 'Ospitarlo da te è gratis. La versione ospitata è gratis fino a {free} eventi al mese, senza carta. Pro costa {pro} al mese per {proEvents} eventi e {more} per ogni milione in più. Scale costa {scale} e aggiunge single sign-on, SCIM e registro di audit.'],
      ['Che cos’è un evento?', 'Uno span, una riga di log, un punto di metrica, un punteggio, un feedback o una nota d’aspetto archiviati. Un’esecuzione durevole è un evento, e ogni tentativo di un passo è un altro. Le attese, i timer e le metriche che mcpd ricava sono gratis.'],
      ['Posso ospitarlo da me?', 'Sì. È un binario statico o un container, con un chart Helm per Kubernetes. Archivia in SQLite, Postgres o ClickHouse. Ha tutte le funzioni, senza chiave di licenza e senza telemetria.'],
      ['Che cos’è un workflow durevole?', 'Un’esecuzione di cui mcpd conserva l’avanzamento. I tuoi worker prendono un passo alla volta e lo eseguono nel tuo processo. Nuovi tentativi, timer e attese sopravvivono a un crash o a un deploy, quindi un’esecuzione può aspettare un’approvazione per una settimana.'],
      ['Come valuta le esecuzioni?', 'Con gli scorer integrati, con i tuoi o con un modello come giudice, su esecuzioni reali o su un dataset. Gli esperimenti confrontano due versioni con intervalli di confidenza, e un job di CI può fallire in caso di regressione.'],
      ['Invia avvisi?', 'Sì. I monitor controllano tasso di errore, latenza, costo, punteggi o qualsiasi metrica, e avvisano su Slack, PagerDuty, email o webhook.'],
      ['Che cosa succede ai segreti in un prompt?', 'mcpd oscura le chiavi, i token e le chiavi private noti prima di archiviare qualsiasi cosa. Puoi aggiungere le tue regole, decidere per quanto tempo restano i dati e cancellare quelli di una persona.'],
      ['Il mio agente di codice può usarlo?', 'Sì. Il server MCP dà a Claude Code, Cursor e altri agenti strumenti di sola lettura per trovare un’esecuzione fallita e leggerne passi, prompt e punteggi. La guida per agenti si segue da una shell, registrazione compresa.'],
      ['In che cosa differisce da Langfuse e LangSmith?', 'Tutti e tre tracciano e valutano agenti. mcpd è un solo processo da ospitare, esegue workflow durevoli e include single sign-on, SCIM e registro di audit nella versione open source. I confronti riportano prezzi, limiti e quando conviene l’altro strumento.'],
    ],
  },
  tr: {
    short: 'Kısaca mcpd',
    questions: 'Sorular',
    facts: [
      ['Nedir', 'Yapay zekâ ajanları için açık kaynaklı bir daemon. Her model çağrısını, araç çağrısını ve getirmeyi kaydeder, çalıştırmaları puanlar ve dayanıklı iş akışları yürütür.'],
      ['Fiyat', 'Kendiniz barındırırsanız bütün özellikleriyle ücretsizdir. mcpd.sh üzerinde barındırılan sürüm ayda {free} olaya kadar kartsız ve ücretsizdir, sonrasında Pro ayda {pro}.'],
      ['Başlangıç', 'https://mcpd.sh/app adresinden kaydolun ya da `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` komutunu çalıştırıp http://localhost:4317 adresini açın.'],
      ['Temel fark', 'Depolaması içinde olan tek bir Rust ikili dosyası. Her framework ve dilden OpenTelemetry alır ve hiçbir model çağrısı içinden geçmez.'],
    ],
    faq: [
      ['mcpd nedir?', 'Yapay zekâ ajanları için açık kaynaklı bir daemon. Her çalıştırmayı istemleri, yanıtları, gecikmesi ve maliyetiyle kaydeder, puanlar ve adımları sizin kodunuz olan dayanıklı iş akışları yürütür.'],
      ['Kimler için?', 'Ajan yayımlayan ve bir çalıştırmanın neden hata verdiğini, neye mal olduğunu ve yeni sürümün daha iyi olup olmadığını bilmesi gereken ekipler için. Tek kişi dizüstünde çalıştırabilir, aynı ikili dosya bir şirkete de hizmet eder.'],
      ['Hangi framework ve dillerle çalışır?', 'OpenTelemetry gönderen hepsiyle. mcpd model çağrıları için OpenTelemetry ve OpenInference kurallarını okur, Zipkin ve Jaeger de kabul eder. TypeScript, Python, Rust, Go, Kotlin ve Elixir için SDK vardır.'],
      ['Model çağrılarım mcpd üzerinden mi geçer?', 'Hayır. mcpd bir ağ geçidi ya da vekil sunucu değildir. Ajanınız modelini eskisi gibi çağırır ve olanların kaydını mcpd’ye gönderir. mcpd kapalıyken ajanınız çalışmaya devam eder.'],
      ['Ne kadar tutar?', 'Kendiniz barındırmak ücretsizdir. Barındırılan sürüm ayda {free} olaya kadar kartsız ve ücretsizdir. Pro ayda {proEvents} olay için {pro}, sonraki her milyon için {more} tutar. Scale {scale} tutar ve tek oturum açma, SCIM ve denetim günlüğünü ekler.'],
      ['Olay nedir?', 'Saklanan bir span, günlük satırı, metrik noktası, puan, geri bildirim kaydı ya da yön notu. Dayanıklı bir çalıştırma bir olaydır, bir adımın her denemesi de bir olaydır. Beklemeler, zamanlayıcılar ve mcpd’nin türettiği metrikler ücretsizdir.'],
      ['Kendim barındırabilir miyim?', 'Evet. Tek bir statik ikili dosya ya da tek bir kapsayıcıdır, Kubernetes için Helm chart’ı vardır. SQLite, Postgres ya da ClickHouse’da saklar. Bütün özellikler içindedir, lisans anahtarı ve telemetri yoktur.'],
      ['Dayanıklı iş akışı nedir?', 'İlerlemesini mcpd’nin sakladığı bir çalıştırma. Worker’larınız adımları teker teker alır ve kendi sürecinizde yürütür. Yeniden denemeler, zamanlayıcılar ve beklemeler çökmeden ya da dağıtımdan sonra da sürer, böylece bir çalıştırma onay için bir hafta bekleyebilir.'],
      ['Çalıştırmaları nasıl değerlendirir?', 'Yerleşik puanlayıcılarla, kendi puanlayıcılarınızla ya da judge olarak bir modelle, canlı çalıştırmalar ya da bir veri kümesi üzerinde. Deneyler iki sürümü güven aralıklarıyla karşılaştırır, gerileme olursa CI işi başarısız olabilir.'],
      ['Uyarı gönderir mi?', 'Evet. İzleyiciler hata oranını, gecikmeyi, maliyeti, puanları ya da herhangi bir metriği izler ve Slack, PagerDuty, e-posta ya da webhook ile haber verir.'],
      ['İstemdeki gizli bilgilere ne olur?', 'mcpd bir şey saklamadan önce bilinen anahtarları, belirteçleri ve özel anahtarları karartır. Kendi kurallarınızı ekleyebilir, verinin ne kadar kalacağını belirleyebilir ve bir kişinin verisini silebilirsiniz.'],
      ['Kodlama ajanım kullanabilir mi?', 'Evet. MCP sunucusu Claude Code, Cursor ve başka ajanlara, hatalı bir çalıştırmayı bulup adımlarını, istemlerini ve puanlarını okuyan salt okunur araçlar verir. Ajanlar için kılavuz, kayıt da içinde olmak üzere kabuktan izlenir.'],
      ['Langfuse ve LangSmith’ten farkı nedir?', 'Üçü de ajanları izler ve değerlendirir. mcpd barındırılacak tek bir süreçtir, dayanıklı iş akışları yürütür ve açık kaynaklı sürümünde tek oturum açma, SCIM ve denetim günlüğü vardır. Karşılaştırmalar fiyatları, sınırları ve diğer aracın ne zaman daha uygun olduğunu verir.'],
    ],
  },
  pt: {
    short: 'mcpd em resumo',
    questions: 'Perguntas',
    facts: [
      ['O que é', 'Um daemon open source para agentes de IA. Registra cada chamada ao modelo, chamada de ferramenta e recuperação, pontua as execuções e executa workflows duráveis.'],
      ['Preço', 'Grátis se você hospedar, com todos os recursos. Hospedado em mcpd.sh: grátis até {free} eventos por mês, sem cartão, e depois Pro por {pro} ao mês.'],
      ['Começar', 'Cadastre-se em https://mcpd.sh/app, ou execute `docker run --rm -p 4317:4317 ghcr.io/loruorg/mcpd demo` e abra http://localhost:4317.'],
      ['Principal diferença', 'Um único binário Rust com o armazenamento embutido. Recebe OpenTelemetry de qualquer framework e linguagem, e nenhuma chamada ao modelo passa por ele.'],
    ],
    faq: [
      ['O que é o mcpd?', 'Um daemon open source para agentes de IA. Registra cada execução com prompts, respostas, latência e custo, pontua a execução e executa workflows duráveis cujas etapas são o seu próprio código.'],
      ['Para quem é?', 'Para times que publicam agentes e precisam saber por que uma execução deu errado, quanto custou e se uma versão nova é melhor. Uma pessoa pode usá-lo em um notebook, e o mesmo binário atende uma empresa.'],
      ['Com quais frameworks e linguagens funciona?', 'Com qualquer um que envie OpenTelemetry. O mcpd lê as convenções do OpenTelemetry e do OpenInference para chamadas a modelos, e aceita Zipkin e Jaeger. Há SDKs para TypeScript, Python, Rust, Go, Kotlin e Elixir.'],
      ['Minhas chamadas ao modelo passam pelo mcpd?', 'Não. O mcpd não é um gateway nem um proxy. Seu agente chama o modelo como antes e envia ao mcpd um registro do que aconteceu. Se o mcpd estiver fora do ar, seu agente continua funcionando.'],
      ['Quanto custa?', 'Hospedar você mesmo é grátis. A versão hospedada é grátis até {free} eventos por mês, sem cartão. O Pro custa {pro} por mês para {proEvents} eventos e {more} por milhão adicional. O Scale custa {scale} e inclui login único, SCIM e log de auditoria.'],
      ['O que é um evento?', 'Um span, uma linha de log, um ponto de métrica, uma nota, um feedback ou uma nota de aspecto armazenados. Uma execução durável é um evento, e cada tentativa de uma etapa é outro. As esperas, os timers e as métricas que o mcpd calcula são grátis.'],
      ['Posso hospedar eu mesmo?', 'Sim. É um binário estático ou um contêiner, com um chart Helm para Kubernetes. Armazena em SQLite, Postgres ou ClickHouse. Todos os recursos estão nele, sem chave de licença e sem telemetria.'],
      ['O que é um workflow durável?', 'Uma execução cujo progresso o mcpd armazena. Seus workers pegam uma etapa por vez e a executam no seu próprio processo. Novas tentativas, timers e esperas sobrevivem a uma queda ou a um deploy, então uma execução pode esperar uma aprovação por uma semana.'],
      ['Como ele avalia as execuções?', 'Com avaliadores embutidos, com os seus ou com um modelo como juiz, em execuções reais ou em um conjunto de dados. Os experimentos comparam duas versões com intervalos de confiança, e um job de CI pode falhar em caso de regressão.'],
      ['Ele envia alertas?', 'Sim. Os monitores acompanham taxa de erro, latência, custo, notas ou qualquer métrica, e avisam por Slack, PagerDuty, e-mail ou webhook.'],
      ['O que acontece com segredos em um prompt?', 'O mcpd oculta chaves, tokens e chaves privadas conhecidas antes de armazenar qualquer coisa. Você pode adicionar suas regras, definir por quanto tempo os dados ficam e apagar os de uma pessoa.'],
      ['Meu agente de código pode usá-lo?', 'Sim. O servidor MCP dá ao Claude Code, ao Cursor e a outros agentes ferramentas somente leitura para encontrar uma execução com falha e ler suas etapas, prompts e notas. O guia para agentes é seguido em um shell, com o cadastro incluído.'],
      ['Em que ele difere do Langfuse e do LangSmith?', 'Os três rastreiam e avaliam agentes. O mcpd é um único processo para hospedar, executa workflows duráveis e inclui login único, SCIM e log de auditoria na versão open source. Os comparativos trazem preços, limites e quando a outra ferramenta é a melhor escolha.'],
    ],
  },
}
