import type { Definition, LaunchOptions, Paths, SettingsTab } from './types'

export interface PathFieldMeta {
  key: keyof Paths
  label: string
  shortLabel: string
  optional?: boolean
  advanced?: boolean
  ext?: string
  help: string
}

export const pathFields: PathFieldMeta[] = [
  {
    key: 'gameDir',
    label: 'مجلد اللعبة',
    shortLabel: 'اللعبة',
    help: 'المجلد اللي فيه game_scarlett_master.exe',
  },
  {
    key: 'larpExe',
    label: 'محرك Absolut (absolut.exe)',
    shortLabel: 'absolut.exe',
    ext: 'exe',
    help: 'مسار absolut.exe',
  },
  {
    key: 'dataDir',
    label: 'مجلد البيانات',
    shortLabel: 'البيانات',
    help: 'الحفظات وملف settings.ini',
  },
  {
    key: 'cacheDir',
    label: 'مجلد ذاكرة الشيدرز',
    shortLabel: 'الذاكرة',
    help: 'الشيدرز المجمّعة وذاكرة الأنابيب',
  },
  {
    key: 'bindings',
    label: 'ربط الماوس ولوحة المفاتيح',
    shortLabel: 'الربط',
    optional: true,
    ext: 'ini',
    help: 'ملف bindings.ini مخصص (اختياري)',
  },
  {
    key: 'shaderReplace',
    label: 'مجلد استبدال الشيدرز',
    shortLabel: 'الشيدرز',
    optional: true,
    advanced: true,
    help: 'اتركه فارغًا لاستخدام مجلد shader-replace/ المرفق',
  },
]

export type LaunchControlType = 'segmented' | 'select' | 'toggle' | 'integer' | 'decimal' | 'dll'

export interface LaunchFieldMeta {
  key: keyof LaunchOptions
  label: string
  description: string
  control: LaunchControlType
  choices?: [string, string][]
  placeholder?: string
  unit?: string
  min?: number
  max?: number
}

const pairChoices = (...values: string[]): [string, string][] => values.map(v => [v, v])

export const launchFields: LaunchFieldMeta[] = [
  {
    key: 'console',
    label: 'ملف تعريف الجهاز',
    description: 'Series S يستهلك VRAM أقل ويصل 60 إطارًا بسهولة أكبر؛ وSeries X يستخدم إعدادات كونسول أعلى.',
    control: 'segmented',
    choices: [
      ['series-s', 'Series S'],
      ['series-x', 'Series X'],
    ],
  },
  {
    key: 'perfOverlay',
    label: 'طبقة الأداء',
    description: 'تُظهر زمن الإطار وFPS واستهلاك VRAM على الشاشة (تبديل فوري بـ F9).',
    control: 'toggle',
  },
  {
    key: 'dsTriggers',
    label: 'زنادات DualSense التكيفية',
    description: 'يرسل تأثيرات زناد PS5 الخاصة باللعبة إلى L2/R2 (مقاومة السلاح ونقرة الخانق بالسيارات) مع منحنى اهتزاز PS5 وشريط الإضاءة. USB وبلوتوث؛ يشتغل تلقائيًا عند توصيل DualSense.',
    control: 'toggle',
  },
  {
    key: 'dsTriggerStrength',
    label: 'قوة الزناد',
    description: 'مدى صلابة الزناد التكيفي عند الضغط.',
    control: 'select',
    choices: [
      ['strong', 'قوي (PS5)'],
      ['medium', 'متوسط'],
      ['weak', 'ضعيف'],
      ['off', 'إيقاف'],
    ],
  },
  {
    key: 'dsLightbar',
    label: 'شريط الإضاءة',
    description: 'الوضع الديناميكي يتبع اللعبة (أضواء الشرطة تومض أحمر وأزرق كما في PS5).',
    control: 'select',
    choices: [
      ['dynamic', 'ديناميكي (اللعبة)'],
      ['off', 'إيقاف'],
      ['blue', 'أزرق'],
      ['red', 'أحمر'],
      ['amber', 'كهرماني'],
      ['magenta', 'أرجواني'],
      ['white', 'أبيض'],
    ],
  },
  {
    key: 'dsHaptics',
    label: 'اهتزاز DualSense (USB)',
    description: 'يشغّل تأثيرات اهتزاز PS5 الخاصة باللعبة على يد التحكم. بالكيبل USB فقط؛ وسماعة اليد تبقى صامتة.',
    control: 'toggle',
  },
  {
    key: 'ultrawide',
    label: 'الشاشة العريضة جدًا',
    description: 'يحمّل مود VI-Ultrawide المرفق: يرندر بدقة شاشتك الأصلية (21:9، 32:9) مع ضبط الواجهة والقوائم عليها. الخيارات في ultrawide\\uw-options.ini.',
    control: 'toggle',
  },
  {
    key: 'allowTearing',
    label: 'السماح بالتمزق (VRR / زمن منخفض)',
    description: 'يستخدم عروض DXGI الممزقة لأقل زمن انتظار مع G-SYNC/FreeSync. أوقفه إذا شفت خط تمزق أفقي على شاشات غير VRR أو لابتوبات هجينة.',
    control: 'toggle',
  },
  {
    key: 'vsync',
    label: 'المزامنة العمودية VSync',
    description: 'يقفل العروض على تردد شاشتك (فاصل مزامنة 1) لإلغاء تمزق الشاشة، حتى مع DLSS Frame Generation إذا دعمه درايفرك.',
    control: 'toggle',
  },
  {
    key: 'skipIntro',
    label: 'تخطي مقاطع البداية',
    description: 'يقفز مباشرة بعد شعارات البداية لشاشة العنوان.',
    control: 'toggle',
  },
  {
    key: 'weatherFix',
    label: 'إصلاح الطقس الديناميكي (تجريبي)',
    description: 'يصلح تجمّد أقفال الطقس وتقدم جدول المواسم والتفاف توقعات اليوم صفر (منقول من sov87/larp-weather-fix). مطفي افتراضيًا.',
    control: 'toggle',
  },
  {
    key: 'asyncCompute',
    label: 'طابور الحساب غير المتزامن',
    description: 'يشغّل أعباء الحساب على طابور D3D12 مخصص لتحسين أدنى الإطارات. أوقفه إذا واجهت كراشات إزالة جهاز GPU مع درايفرات قديمة.',
    control: 'toggle',
  },
  {
    key: 'lazyPipelines',
    label: 'تجميع الأنابيب الكسول',
    description: 'اختصار للمطورين والقياس — خلّه مطفي للعب العادي حتى تتجنب تجميدات تجميع 2–8 ثوانٍ.',
    control: 'toggle',
  },
  {
    key: 'subrenderWorkers',
    label: 'عمال الرندر الفرعي',
    description: 'خيوط تسجيل الأوامر (النطاق الصحيح: 5–8؛ المحرك يحدّ خارج هذا النطاق).',
    control: 'select',
    choices: pairChoices('5', '6', '7', '8'),
  },
  {
    key: 'dlssPreset',
    label: 'إعداد DLSS المسبق',
    description: 'إعداد رندر Transformer / CNN لـ DLSS. الطبقة الافتراضية Preset K.',
    control: 'select',
    choices: [['default', 'الافتراضي (K)'], ...pairChoices('M', 'L', 'K', 'J', 'E', 'D', 'C', 'B', 'A')],
  },
  {
    key: 'dlssInt8',
    label: 'تسريع DLSS INT8 (RTX 20/30)',
    description: 'نوى عتاد INT8 Tensor Core لـ DLSS SR وإعادة بناء الأشعة على كروت RTX 20/30 (dlssg_sm86). الوضع التلقائي يسرّع RR (كل الأوضاع) وSR بالأداء/الأداء الفائق؛ وPreset M/L يفرض INT8 على كل أوضاع الجودة بما فيها Quality. مع تشغيل MFG Unlocker، حزمة INT8 تتولى توليد إطارات DLSS بنفسها ولا يُحمّل الـUnlocker (الاثنان معًا يسببون كراش).',
    control: 'select',
    choices: [
      ['off', 'إيقاف (FP16 الأصلي)'],
      ['auto-precision', 'تلقائي · دقة (INT8)'],
      ['auto-performance', 'تلقائي · أداء (INT8 2:4)'],
      ['m-int8', 'Preset M · دقة (INT8)'],
      ['m-perf', 'Preset M · أداء (INT8 2:4)'],
      ['l-int8', 'Preset L · دقة (INT8)'],
      ['l-perf', 'Preset L · أداء (INT8 2:4)'],
    ],
  },
  {
    key: 'mipBias',
    label: 'انحياز Mip للخامات',
    description: 'يستبدل انحياز mip لخامات الطبقة. القيم السالبة تجعل الخامات أوضح.',
    control: 'decimal',
    placeholder: 'تلقائي',
  },
  {
    key: 'streamBudget',
    label: 'ميزانية البث',
    description: 'يحدّ ذاكرة بث الخامات والهندسة التي تطلبها اللعبة.',
    control: 'integer',
    min: 1,
    placeholder: 'الافتراضي',
    unit: 'MB',
  },
  {
    key: 'cardBudget',
    label: 'ميزانية VRAM الكرت',
    description: 'يحدّ ميزانية تخصيص VRAM التي تستخدمها طبقة التوافق.',
    control: 'integer',
    min: 1,
    placeholder: 'الافتراضي',
    unit: 'MB',
  },
  {
    key: 'dstorageCacheGb',
    label: 'حد ذاكرة DirectStorage',
    description: 'الحد الأقصى للبيانات المفكوكة المحفوظة بذاكرة قرص DirectStorage.',
    control: 'integer',
    min: 0,
    placeholder: '256',
    unit: 'GB',
  },
  {
    key: 'ultimateEdition',
    label: 'Ultimate Edition',
    description: 'حق إضافة تملكه · 9PN4LLBR8RCH',
    control: 'toggle',
  },
  {
    key: 'viceCityPack',
    label: 'حزمة Vice City',
    description: 'حق إضافة تملكه · 9PLVSSH8849X',
    control: 'toggle',
  },
]

export const settingsTabs: { id: SettingsTab; label: string }[] = [
  { id: 'graphics', label: 'الرسوميات' },
  { id: 'upscaling', label: 'التحسين وتوليد الإطارات' },
  { id: 'keybinds', label: 'الأزرار' },
  { id: 'game', label: 'اللعبة والمسارات' },
  { id: 'advanced', label: 'متقدم' },
]

export interface KeybindActionMeta {
  key: string
  label: string
  pad: string
  description: string
}

export interface KeybindGroupMeta {
  title: string
  collapsible?: boolean
  actions: KeybindActionMeta[]
}

export const sprintModeOptions: SegmentedOption[] = [
  { value: 'tap', label: 'نقرة A' },
  { value: 'holda', label: 'امسك A' },
  { value: 'click', label: 'نقرة LS' },
  { value: 'hold', label: 'امسك LS' },
]

export const promptStyleOptions: SegmentedOption[] = [
  { value: 'auto', label: 'تلقائي (PC)' },
  { value: 'keys', label: 'مفاتيح PC' },
  { value: 'xbox', label: 'Xbox' },
  { value: 'playstation', label: 'PlayStation' },
]

export const autoCenterOptions: SegmentedOption[] = [
  { value: 'auto', label: 'تلقائي (1.5ث)' },
  { value: 'off', label: 'إيقاف' },
  { value: 'on', label: 'الأصلي' },
]

export const keybindGroups: KeybindGroupMeta[] = [
  {
    title: 'إجراءات PC الأصلية',
    actions: [
      { key: 'Headlights', label: 'الأضواء', pad: 'Native', description: 'يبدّل أضواء المركبة بدون انحناء (H افتراضيًا).' },
      { key: 'QuickThrow', label: 'رمي سريع / تفجير', pad: 'Native', description: 'يرمي القابل للرمي المجهز أثناء التصويب ويفجّر المتفجرات (G افتراضيًا).' },
      { key: 'SwitchShoulder', label: 'تبديل كتف الكاميرا', pad: 'Native', description: 'يبدّل كتف التصويب الأيمن/الأيسر بدون قفز (X افتراضيًا).' },
      { key: 'Dive', label: 'الغوص تحت الماء', pad: 'Native', description: 'يغوص تحت الماء أثناء السباحة (Ctrl افتراضيًا).' },
      { key: 'VehicleAim', label: 'تصويب من المركبة', pad: 'Native', description: 'يُصوّب من السيارات والقوارب بدون فرملة أو فتح عجلة الأسلحة (RMB افتراضيًا).' },
      { key: 'Focus', label: 'التركيز / قدرة خاصة', pad: 'LS+RS', description: 'زر واحد للتركيز/القدرة الخاصة (CapsLock أو Mouse4 افتراضيًا).' },
    ],
  },
  {
    title: 'المركبات والطائرات',
    actions: [
      { key: 'Handbrake', label: 'فرامل اليد', pad: 'Car A', description: 'فرامل يد السيارة أثناء القيادة؛ والمسافة تبقى قفزًا على الأقدام وبالقوارب.' },
      { key: 'AircraftYawLeft', label: 'انعطاف الطائرة يسارًا', pad: 'Air X', description: 'الدفة يسارًا أثناء الطيران بالطائرات أو المروحيات أو المناطيد (Q افتراضيًا).' },
      { key: 'AircraftYawRight', label: 'انعطاف الطائرة يمينًا', pad: 'Air B', description: 'الدفة يمينًا أثناء الطيران بالطائرات أو المروحيات أو المناطيد (E افتراضيًا).' },
    ],
  },
  {
    title: 'الحركة والركض',
    actions: [
      { key: 'MoveUp', label: 'تقدم / تسارع', pad: 'LS Up', description: 'يمشي أو يركض أو يسرّع المركبات للأمام.' },
      { key: 'MoveDown', label: 'تراجع / فرملة', pad: 'LS Down', description: 'يمشي للخلف أو يفرمل/يعكس المركبات.' },
      { key: 'MoveLeft', label: 'يسار / توجيه لليسار', pad: 'LS Left', description: 'يتحرك جانبيًا أو يوجه لليسار.' },
      { key: 'MoveRight', label: 'يمين / توجيه لليمين', pad: 'LS Right', description: 'يتحرك جانبيًا أو يوجه لليمين.' },
      { key: 'Sprint', label: 'زر الركض التلقائي (اختياري)', pad: 'Sprint', description: 'زر ركض تلقائي إضافي اختياري (Shift أصلًا يركض عبر A بنظام Classic).' },
    ],
  },
  {
    title: 'القتال والإجراءات',
    actions: [
      { key: 'RT', label: 'إطلاق النار / هجوم', pad: 'RT', description: 'الزناد الرئيسي (إطلاق على الأقدام، إطلاق بالمركبات).' },
      { key: 'LT', label: 'التصويب / الفرملة', pad: 'LT', description: 'الزناد الأيسر (تصويب على الأقدام، إبطاء سينمائي).' },
      { key: 'A', label: 'ركض / تأكيد', pad: 'A', description: 'امسك Shift للركض بنظام Classic؛ وEnter يؤكد القوائم.' },
      { key: 'B', label: 'إعادة تعبئة / إلغاء / قتال قريب', pad: 'B', description: 'يعيد تعبئة السلاح أو يضرب قريبًا أو يرجع بالقوائم.' },
      { key: 'X', label: 'قفز / تسلق / قفز قارب', pad: 'X', description: 'قفز أو تسلق أو قفز قارب أو القيادة التلقائية السينمائية.' },
      { key: 'Y', label: 'دخول / خروج المركبة', pad: 'Y', description: 'يدخل المركبات أو يخطفها أو يخرج منها.' },
      { key: 'LB', label: 'عجلة الأسلحة', pad: 'LB', description: 'امسك Tab لعجلة الأسلحة (الماوس يختار؛ والعجلة تدور بين العناصر).' },
      { key: 'RB', label: 'احتماء / إطلاق من السيارة', pad: 'RB', description: 'يحتمي على الأقدام أو يطلق من المركبات.' },
      { key: 'LS', label: 'انحناء / بوق / معدات هبوط', pad: 'LS', description: 'ينحني على الأقدام، أو بوق بالسيارات، أو معدات هبوط بالطائرات.' },
      { key: 'RS', label: 'النظر للخلف', pad: 'RS', description: 'ينظر للخلف على الأقدام وبالمركبات (C أو النقر الأوسط).' },
    ],
  },
  {
    title: 'القوائم والـ D-Pad',
    actions: [
      { key: 'Menu', label: 'قائمة الإيقاف', pad: 'Menu', description: 'يفتح قائمة الإيقاف باللعبة والخريطة.' },
      { key: 'View', label: 'تغيير الكاميرا', pad: 'View', description: 'يدور بين مسافة الكاميرا ومنظور الشخص الأول.' },
      { key: 'DpadUp', label: 'D-Pad لأعلى / الهاتف', pad: 'D-Up', description: 'يفتح الهاتف / يتنقل لأعلى.' },
      { key: 'DpadDown', label: 'D-Pad لأسفل', pad: 'D-Down', description: 'عجلة الشخصية / زوم الرادار.' },
      { key: 'DpadLeft', label: 'D-Pad لليسار', pad: 'D-Left', description: 'إجراء سياقي يسار / راديو.' },
      { key: 'DpadRight', label: 'تفاعل / D-Pad لليمين', pad: 'D-Right', description: 'تفاعل سياقي وقائمة الشريك وبديل الأضواء (E أو السهم الأيمن).' },
    ],
  },
  {
    title: 'تحكم العصا اليمنى بالألعاب المصغرة',
    collapsible: true,
    actions: [
      { key: 'RightStickMouse', label: 'امسك للماوس بالعصا اليمنى', pad: '360° RS', description: 'امسك Alt لتوجيه العصا اليمنى 360° بالماوس أثناء تشغيل السيارات أو فتح الأقفال أو الصيد (يشتغل تلقائيًا بالألعاب المصغرة المكتشفة).' },
      { key: 'LookUp', label: 'العصا اليمنى لأعلى', pad: 'RS Up', description: 'بديل لوحة مفاتيح للعصا اليمنى لأعلى (I افتراضيًا).' },
      { key: 'LookDown', label: 'العصا اليمنى لأسفل', pad: 'RS Down', description: 'بديل لوحة مفاتيح للعصا اليمنى لأسفل (K افتراضيًا).' },
      { key: 'LookLeft', label: 'العصا اليمنى لليسار', pad: 'RS Left', description: 'بديل لوحة مفاتيح للعصا اليمنى لليسار (J افتراضيًا).' },
      { key: 'LookRight', label: 'العصا اليمنى لليمين', pad: 'RS Right', description: 'بديل لوحة مفاتيح للعصا اليمنى لليمين (L افتراضيًا).' },
    ],
  },
]

/** Player-facing primary Graphics tab fields (in clean player priority order). */
export const graphicsTabFields: string[] = [
  'console',
  'display_mode',
  'hdr',
  'resolution',
  'ultrawide',
  'allowTearing',
  'vsync',
  'frame_rate',
  'texture_detail',
  'gamma',
  'perfOverlay',
]

/** DualSense options shown on the Controls page. */
export const dualsenseFields: string[] = ['dsTriggers', 'dsTriggerStrength', 'dsLightbar', 'dsHaptics']

/** Post-processing & screen effect toggles shown under Graphics. */
export const postfxFields: string[] = [
  'motion_blur',
  'depth_of_field',
  'vignette',
  'aim_vignette',
  'dark_edges',
  'heat_haze',
]

/** World detail & population: lower to cut CPU load in the city (applied live). */
export const worldFields: string[] = ['draw_scale', 'crowd_density', 'traffic_density']

/** Dedicated Upscaling & Frame Gen tab fields. */
export const upscalingTabFields: string[] = [
  'upscaler',
  'upscaler_mode',
  'dlssPreset',
  'upscaler_sharpening',
  'upscaler_sharpener',
  'frame_generation',
  'frame_generator',
  'reflex',
]

/** Game & everyday paths tab (launch preference + core user directories). */
export const gameTabLaunchFields: string[] = ['skipIntro', 'weatherFix']
export const gameTabPathKeys: (keyof Paths)[] = ['gameDir', 'larpExe', 'dataDir', 'cacheDir', 'bindings']

/** Advanced tuning fields moved cleanly out of everyday tabs. */
export const advancedEngineFields: string[] = [
  'asyncCompute',
  'lazyPipelines',
  'subrenderWorkers',
  'mipBias',
  'streamBudget',
  'cardBudget',
  'dstorageCacheGb',
  'scaling_mode',
  'taa',
  'motion_blur_limit',
  'motion_blur_scale',
  'sync_interval',
]

export const advancedOverrideFields: string[] = ['ultimateEdition', 'viceCityPack']

/** Friendly player-facing description overrides for common settings.ini fields. */
export const friendlyDescriptions: Record<string, string> = {
  display_mode: 'بدون إطار يملأ الشاشة كاملة بـ Direct Flip وتبديل فوري بـ Alt+Tab (الافتراضي). وبنافذة يستخدم إطارًا قياسيًا قابلًا للتحريك. Alt+Enter يبدّل بأي وقت.',
  hdr: 'إخراج HDR10 (BT.2020 PQ). يحتاج تفعيل HDR بالويندوز على شاشة HDR؛ ويرجع نظيفًا لـ SDR غير ذلك (يُطبق بالتشغيل التالي).',
  resolution: 'دقة عرض الإخراج.',
  frame_rate: 'حد معدل الإطارات المستهدف. اتركه تلقائي أو اختر 60 لسلاسة ثابتة.',
  upscaler: 'يرندر بدقة داخلية أقل ويعيد بناء الصورة بنظافة عبر DLSS أو FSR أو XeSS.',
  upscaler_mode: 'الجودة الأعلى ترندر بكسلات أصلية أكثر؛ والأداء يعطي FPS أعلى. الأصلي / DLAA يرندر بالدقة الكاملة لأفضل صورة (يحتاج VRAM أكثر؛ على Series S المحرك يتحقق من جاهزية البرك أولًا ويرجع لـQuality إن لم تجهز).',
  ray_reconstruction: 'يستبدل منقّيات RT المكانية المدمجة بـ NVIDIA DLSS Ray Reconstruction (Preset F). يحتاج nvngx_dlssd.dll بملفات التشغيل.',
  upscaler_sharpening: 'قوة الحدة بعد التكبير (AMD RCAS/CAS الآمن مع HDR لـ DLSS، وRCAS المدمج لـ FSR).',
  upscaler_sharpener: 'فلتر حدة DLSS: RCAS يمنع الهالات ويخفف حبيبات RT (الافتراضي)؛ وCAS يضيف تباينًا دقيقًا إضافيًا.',
  frame_generation: 'يُدخل إطارات مولّدة بين المرندرة لحركة أنعم (DLSS حتى 6×؛ FSR عند 2×؛ وXeSS عند 2× على NVIDIA/AMD وحتى 4× على Intel Arc).',
  frame_generator: 'DLSS يستخدم NVIDIA Streamline (‏2×–4×)؛ وFSR يشتغل على أي كرت (2×)؛ وXeSS يشتغل 2× على NVIDIA/AMD و2×–4× على Intel Arc.',
  reflex: 'يقلل زمن استجابة الإدخال، ومفيد خصوصًا مع DLSS Frame Generation.',
  texture_detail: 'خفض تفاصيل الخامات يوفر VRAM على كروت 8GB.',
  motion_blur: 'تمويه حركة الكاميرا والأجسام.',
  depth_of_field: 'تجريبي. الإيقاف يبقي المشاهد والخلفيات البعيدة حادة (يُطبق بالتشغيل التالي).',
  vignette: 'تجريبي. الإيقاف يزيل تعتيم الزوايا؛ ويستخدم شيدر مركّب مترجم بالتشغيل التالي.',
  aim_vignette: 'تجريبي (بناء 1.0.2.1). الإيقاف يزيل التعتيم الإضافي عند التصويب أو القيادة السريعة.',
  dark_edges: 'تجريبي (جزئي). الإيقاف يزيل التدرجات الداكنة أعلى/أسفل/جوانب الشاشة؛ وأعد تفعيله إذا ظهرت عيوب مكعبة.',
  heat_haze: 'تجريبي. الإيقاف يتخطى تشوه وميض الحرارة بالتركيب المبكر والتشتت مع بقاء السماء والجو سليمين.',
  draw_scale: 'مدى رسم الأجسام والعشب. أقل من 100% يقطع نداءات رسم المعالج بالمدينة؛ والتغييرات تُطبق فورًا.',
  crowd_density: 'عدد المشاة المنتشرين. الأقل يقطع ذكاء المعالج وحمل الرسم؛ والتغييرات تُطبق فورًا.',
  traffic_density: 'عدد مركبات الطرق والمتوقفة. الأقل يقطع محاكاة المعالج وحمل الرسم؛ والتغييرات تُطبق فورًا.',
  gamma: 'منحنى سطوع الشاشة. التلقائي يطابق افتراضي الكونسول (2.40).',
}

/** Arabic display labels for engine settings (keys/values stay untouched). */
export const settingLabelOverrides: Record<string, string> = {
  display_mode: 'وضع النافذة',
  resolution: 'الدقة',
  texture_detail: 'تفاصيل الخامات',
  gamma: 'السطوع',
  frame_rate: 'حد الإطارات',
  upscaler: 'مُحسّن الصورة',
  upscaler_mode: 'وضع محسّن الصورة',
  ray_reconstruction: 'إعادة بناء الأشعة',
  upscaler_sharpening: 'حدة محسّن الصورة',
  upscaler_sharpener: 'فلتر حدة DLSS',
  frame_generation: 'توليد الإطارات',
  frame_generator: 'مولّد الإطارات',
  reflex: 'تقليل زمن الاستجابة (Reflex)',
  motion_blur: 'تمويه الحركة',
  depth_of_field: 'عمق الميدان',
  vignette: 'تعتيم الحواف',
  aim_vignette: 'تعتيم التصويب',
  dark_edges: 'الحواف الداكنة',
  heat_haze: 'وهج الحرارة',
  draw_scale: 'مدى الرسم',
  crowd_density: 'كثافة المشاة',
  traffic_density: 'كثافة المرور',
  scaling_mode: 'وضع التحجيم',
  taa: 'مضاد التعرج TAA',
  sync_interval: 'فاصل المزامنة',
  motion_blur_limit: 'حد تمويه الحركة',
  motion_blur_scale: 'مقياس تمويه الحركة',
}

export interface SegmentedOption {
  value: string
  label: string
  matches?: string[]
  disabled?: boolean
  title?: string
}

export const segmentedTitleControls: Record<string, SegmentedOption[]> = {
  display_mode: [
    { value: 'default', label: 'بدون إطار', matches: ['default', 'borderless'] },
    { value: 'windowed', label: 'بنافذة' },
  ],
  hdr: [
    { value: 'default', label: 'إيقاف', matches: ['default', 'off'] },
    { value: 'on', label: 'تشغيل' },
  ],
  frame_rate: [
    { value: 'default', label: 'تلقائي' },
    { value: '20', label: '20' },
    { value: '30', label: '30' },
    { value: '40', label: '40' },
    { value: '60', label: '60' },
    { value: '90', label: '90' },
    { value: '120', label: '120' },
    { value: '144', label: '144' },
    { value: '165', label: '165' },
    { value: '240', label: '240' },
  ],
  upscaler: [
    { value: 'default', label: 'تلقائي' },
    { value: 'off', label: 'إيقاف' },
    { value: 'dlss', label: 'DLSS' },
    { value: 'fsr', label: 'FSR' },
    { value: 'xess', label: 'XeSS' },
  ],
  ray_reconstruction: [
    { value: 'off', label: 'إيقاف', matches: ['default', 'off'] },
    { value: 'on', label: 'تشغيل' },
  ],
  upscaler_sharpener: [
    { value: 'default', label: 'RCAS', matches: ['default', 'rcas'] },
    { value: 'cas', label: 'CAS' },
  ],
  frame_generation: [
    { value: 'default', label: 'إيقاف', matches: ['default', 'off'] },
    { value: '2x', label: '2×' },
    { value: '3x', label: '3×' },
    { value: '4x', label: '4×' },
    { value: '5x', label: '5×' },
    { value: '6x', label: '6×' },
  ],
  frame_generator: [
    { value: 'default', label: 'تلقائي' },
    { value: 'dlss', label: 'DLSS' },
    { value: 'fsr', label: 'FSR' },
    { value: 'xess', label: 'XeSS' },
  ],
  reflex: [
    { value: 'default', label: 'تلقائي' },
    { value: 'off', label: 'إيقاف' },
    { value: 'on', label: 'تشغيل' },
    { value: 'boost', label: 'تعزيز' },
  ],
  texture_detail: [
    { value: 'default', label: 'كامل', matches: ['default', 'full'] },
    { value: '1 level down', label: 'مستوى −1' },
    { value: '2 levels down', label: 'مستوى −2' },
  ],
  taa: [
    { value: 'default', label: 'تلقائي' },
    { value: '0', label: 'إيقاف (0)' },
    { value: '1', label: '1' },
    { value: '2', label: '2' },
  ],
  motion_blur: [
    { value: 'default', label: 'تلقائي' },
    { value: 'off', label: 'إيقاف' },
    { value: 'on', label: 'تشغيل' },
  ],
}

export function isBinarySwitchDef(def: Definition): boolean {
  return def.choices.length === 2 && def.choices[0] === 'off' && def.choices[1] === 'on'
}

export function advancedGroup({ key }: Definition): string {
  if (key.includes('shadow') || key.startsWith('rt_') || key === 'bvh_quality') return 'الظلال وتتبع الأشعة'
  if (
    /(lighting|illumination|transmission|subsurface|volumetrics|lens_flares|timecycle)/.test(key) &&
    !key.startsWith('water_')
  ) {
    return 'الإضاءة والإضاءة الشاملة'
  }
  if (/(water|mirror|reflection|ssro)/.test(key)) return 'الماء والانعكاسات'
  if (key.startsWith('vehicle_') || key.startsWith('ped_')) return 'العالم والمركبات والمشاة'
  if (/(lod|texture|tex_|mip|cull|imposter)/.test(key) && !key.startsWith('weapon_')) return 'LOD والبث'
  return 'العالم والمركبات والمشاة'
}

export const advancedGroups = [
  'الظلال وتتبع الأشعة',
  'الإضاءة والإضاءة الشاملة',
  'الماء والانعكاسات',
  'LOD والبث',
  'العالم والمركبات والمشاة',
]

export const runtimeHighlights: Record<string, string> = {
  agility: 'نواة D3D12',
  sdl: 'النافذة والإدخال',
  dlss: 'تكبير RTX',
  'dlss-rr': 'إعادة بناء أشعة RTX',
  'dlss-int8': 'تسريع INT8 لـ RTX 20/30',
  fsr: 'FSR الشامل',
  xess: 'Intel XeSS (تكبير + توليد)',
  streamline: 'توليد إطارات DLSS + Reflex',
  mfg: 'فك قفل توليد DLSS لـ RTX 20/30/40',
}

/* Crisp 1.5px stroke monochrome SVG icons (100% inline, CSP 'self' compliant) */
export const icons = {
  setup: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 1.8 13.2 4v3.6c0 3.1-2.2 5.6-5.2 6.6-3-1-5.2-3.5-5.2-6.6V4L8 1.8Z"/><path d="m5.6 8 1.7 1.7 3.2-3.4"/></svg>`,
  brand: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="3"/><path d="M7.5 7.5 12 16.5l4.5-9" stroke-linecap="round" stroke-linejoin="round"/></svg>`,
  home: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" aria-hidden="true"><path d="M2 7 8 2l6 5v7H9.8V9.5H6.2V14H2Z"/></svg>`,
  play: `<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M4.2 2.8a.6.6 0 0 1 .9-.52l8.1 4.8a.6.6 0 0 1 0 1.04l-8.1 4.8a.6.6 0 0 1-.9-.52V2.8Z"/></svg>`,
  stop: `<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><rect x="3.5" y="3.5" width="9" height="9" rx="1.2"/></svg>`,
  shaders: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.2 13.5 5.4v5.2L8 13.8 2.5 10.6V5.4L8 2.2Z"/><path d="M2.5 5.4 8 8.6l5.5-3.2M8 8.6v5.2"/></svg>`,
  settings: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><path d="M2.5 4.2h11M2.5 8h11M2.5 11.8h11"/><circle cx="5.5" cy="4.2" r="1.5" fill="var(--bg-elevated)"/><circle cx="10.5" cy="8" r="1.5" fill="var(--bg-elevated)"/><circle cx="6.8" cy="11.8" r="1.5" fill="var(--bg-elevated)"/></svg>`,
  runtimes: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2 13.5 5 8 8 2.5 5 8 2Z"/><path d="M2.5 8 8 11l5.5-3"/><path d="M2.5 11 8 14l5.5-3"/></svg>`,
  console: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="2.5" width="12" height="11" rx="1.8"/><path d="M4.8 6.4 7 8.4l-2.2 2M8.4 10.4h2.8"/></svg>`,
  palette: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><circle cx="8" cy="8" r="5.8"/><path d="M8 2.2a5.8 5.8 0 0 1 0 11.6V2.2Z" fill="currentColor"/></svg>`,
  search: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><circle cx="7.2" cy="7.2" r="4.5"/><path d="m10.8 10.8 2.8 2.8"/></svg>`,
  revert: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 5.5H10a3.5 3.5 0 1 1 0 7H6.5"/><path d="M6.2 3.2 3.8 5.5l2.4 2.3"/></svg>`,
  folder: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 4.2A1.2 1.2 0 0 1 3.2 3h3l1.3 1.5h5.3A1.2 1.2 0 0 1 14 5.7v6.1a1.2 1.2 0 0 1-1.2 1.2H3.2A1.2 1.2 0 0 1 2 11.8V4.2Z"/></svg>`,
  copy: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="5.5" y="5.5" width="8" height="8" rx="1.2"/><path d="M10.5 5.5V3.7A1.2 1.2 0 0 0 9.3 2.5H3.7a1.2 1.2 0 0 0-1.2 1.2v5.6a1.2 1.2 0 0 0 1.2 1.2h1.8"/></svg>`,
  check: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m3.5 8.4 3 3 6-6.4"/></svg>`,
  shieldCheck: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2 13 4v4c0 3.1-2.1 5.1-5 6-2.9-.9-5-2.9-5-6V4l5-2Z"/><path d="m5.8 8.1 1.5 1.5 3.1-3.3"/></svg>`,
  chevron: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m4.5 6.2 3.5 3.6 3.5-3.6"/></svg>`,
  close: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true"><path d="m4.2 4.2 7.6 7.6M11.8 4.2l-7.6 7.6"/></svg>`,
  spark: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.2v11.6M2.2 8h11.6M4.2 4.2l7.6 7.6M11.8 4.2l-7.6 7.6"/></svg>`,
  refresh: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 8a5 5 0 1 1-1.3-3.4L13 6"/><path d="M13 2.8V6H9.8"/></svg>`,
  download: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.5v7.8M5 7.5 8 10.6l3-3.1M3 13h10"/></svg>`,
  upload: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 10.5V2.7M5 5.6 8 2.5l3 3.1M3 13h10"/></svg>`,
  info: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><circle cx="8" cy="8" r="5.8"/><path d="M8 7.3v3.5"/><circle cx="8" cy="5.1" r=".6" fill="currentColor" stroke="none"/></svg>`,
  arrowRight: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3.5 8h9M8.8 4.2 12.5 8l-3.7 3.8"/></svg>`,
  winMin: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><path d="M3.5 8.5h9"/></svg>`,
  winMax: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" aria-hidden="true"><rect x="3.5" y="3.5" width="9" height="9" rx="1"/></svg>`,
  winRestore: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" aria-hidden="true"><rect x="3.2" y="5" width="7.8" height="7.8" rx="1"/><path d="M5.5 5V3.8a1 1 0 0 1 1-1h5.8a1 1 0 0 1 1 1v5.8a1 1 0 0 1-1 1H11"/></svg>`,
  winClose: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" aria-hidden="true"><path d="m4 4 8 8M12 4l-8 8"/></svg>`,
}
