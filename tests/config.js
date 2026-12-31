import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import {loadConfig, saveConfig, packet, watchConfig, selectMonitor, displaySettings, defaults, choices} from '../extension/config.js';
import {translator, resolveLanguage} from '../extension/i18n.js';
import {accent, effectiveTheme, nextWeatherCity, saveLook, savedLooks, weatherPlaces} from '../extension/config.js';
import {dashboardKeys, saveDashboard, savedDashboards} from '../extension/config.js';

function check(ok, message) {
    if (!ok)
        throw new Error(message);
}
const dir = GLib.dir_make_tmp('island-config-XXXXXX');
const path = dir + '/config.ini';
try {
    const fallback = loadConfig(path);
    const look = {...defaults, theme:'vinyl', lightTheme:'glass', followSystem:true, colorMode:'custom',
        accentColor:'#1023ab', connector:'DP-2', screenshots:true, clipboard:true, radius:38,
        motionProfile:'soft', fluidSplit:false};
    check(effectiveTheme(look,'prefer-dark')==='vinyl' && effectiveTheme(look,'default')==='glass',
        'system color scheme');
    check(accent(look)==='#1023ab' && accent({...look,accentColor:'invalid'})===defaults.accentColor,
        'validated custom accent');
    saveLook('日落 · Sunset',look,path);
    const saved = savedLooks(path).get('日落 · Sunset');
    check(saved.motionProfile === 'soft' && saved.fluidSplit === false && saved.duet,
        'appearance presets keep motion settings separate from the dual layout');
    check(saved.radius===38 && saved.accentColor==='#1023ab' && saved.theme==='vinyl' &&
        !('connector' in saved || 'scale' in saved || 'clipboard' in saved || 'screenshots' in saved),
        'appearance presets exclude personal data and display settings');
    saveLook('日落 · Sunset',null,path);
    check(!savedLooks(path).size,'preset removal');
    const dayNight = {...defaults, theme:'liquid', liquidTone:'mist', lightTheme:'mist', followSystem:true};
    saveLook('Morning', dayNight, path);
    const paired = savedLooks(path).get('Morning');
    check(effectiveTheme(paired, 'prefer-dark') === 'liquid' &&
        effectiveTheme(paired, 'prefer-light') === 'mist' && effectiveTheme(paired, 'default') === 'mist' &&
        paired.liquidTone === 'mist' && paired.duet, 'light theme and liquid finish coexist in a preset');
    saveLook('Morning', null, path);
    check(fallback.scale === 1.25 && fallback.noticeScale === 1.15 &&
        fallback.compactScale === 1 && fallback.autoFit, 'expanded, notice and compact defaults');
    check(!fallback.ChatGPTAuto && !fallback.ClaudeAuto && !fallback.GeminiAuto &&
        !fallback.DeepSeekAuto && fallback.GeminiTarget === 50, 'automatic collection is opt-in');
    saveConfig({GeminiAuto:true,GeminiTarget:12000},path);
    const ai = packet(loadConfig(path)).deepUnpack()[0];
    check(ai.GeminiAuto.unpack() && ai.GeminiTarget.unpack()===10000, 'automatic source and daily target');
    check(fallback.theme==='adaptive' && fallback.duet, 'adaptive appearance defaults');
    check(fallback.motionProfile === 'balanced' && fallback.fluidSplit &&
        ai.motionProfile.unpack() === 'balanced' && ai.fluidSplit.unpack(),
        'existing configurations without motion settings use balanced, fluid transitions');
    for (const motionProfile of ['balanced', 'soft', 'snappy']) {
        saveConfig({motionProfile, fluidSplit:false}, path);
        const motion = packet(loadConfig(path)).deepUnpack()[0];
        check(motion.motionProfile.unpack() === motionProfile && !motion.fluidSplit.unpack() &&
            motion.duet.unpack() && motion.motionSpeed.unpack() === 1, 'motion profile and split packet ' + motionProfile);
    }
    saveConfig({motionProfile:'constructor', fluidSplit:true}, path);
    check(loadConfig(path).motionProfile === 'balanced', 'invalid motion profile falls back to balanced');
    saveLook('Legacy', {theme:'adaptive', motionSpeed:1.4}, path);
    const legacyLook = savedLooks(path).get('Legacy');
    check(legacyLook.motionSpeed === 1.4 && !('motionProfile' in legacyLook || 'fluidSplit' in legacyLook),
        'old presets do not override newer motion preferences');
    saveLook('Legacy', null, path);
    const themes = ['adaptive','vinyl','black','glass','aura','liquid','mist'];
    check([choices.theme, choices.lightTheme].every(group => Object.keys(group).join() === themes.join()),
        'Morning Mist appended to both selectors without reordering older themes');
    for (const theme of themes) {
        saveConfig({theme,duet:false},path);
        const values=packet(loadConfig(path)).deepUnpack()[0];
        check(values.theme.unpack()===theme&&!values.duet.unpack(),'live layout and opt-out '+theme);
    }
    check(fallback.followMode==='fixed' && fallback.followDelay === 185 && fallback.magnet==='normal' && fallback.unreadLight &&
        !fallback.spectrum && fallback.spectrumStyle==='bars' && fallback.liquidBlur===22 &&
        fallback.liquidTone==='mist' && fallback.launcherRank===12,'interactive feature defaults');
    check(fallback.home === 'files' && fallback.idle === 'auto' && fallback.dashboardSmart,
        'navigation reordering leaves the default panel and idle display unchanged');
    const navigation = ['dashboard','music','files','focus','inbox','agenda','monitor','clipboard',
        'ai','devices','transfers','launcher','weather'];
    const unranked = loadConfig(path);
    check(navigation.every((key, i) => fallback[key+'Rank'] === i+1 && unranked[key+'Rank'] === i+1),
        'new and existing configurations without navigation overrides use the same order');
    const oldPath = dir + '/v19.ini';
    GLib.file_set_contents(oldPath, '[Island]\nfilesRank=0\naiRank=2\nweatherRank=5\ntheme=liquid\nliquidTone=mist\n');
    const legacy = loadConfig(oldPath);
    check(legacy.filesRank === 0 && legacy.aiRank === 2 && legacy.weatherRank === 5 &&
        legacy.focusRank === 2 && legacy.inboxRank === 3 && legacy.musicRank === 4 && legacy.dashboardRank === 13 &&
        legacy.theme === 'liquid' && legacy.liquidTone === 'mist', 'partial legacy order keeps old defaults and overrides');
    saveConfig({focusRank: 0, theme:'mist'}, oldPath);
    const edited = loadConfig(oldPath);
    check(edited.theme === 'mist' && edited.focusRank === 0 && edited.inboxRank === 3 &&
        edited.dashboardRank === 13 && edited.weatherRank === 5, 'further edits preserve legacy navigation');
    GLib.unlink(oldPath);
    const keys = ['dashboardWeather', 'dashboardFocus', 'dashboardAgenda', 'dashboardTransfers',
        'dashboardAi', 'dashboardFiles', 'dashboardMonitor'];
    check(keys.every((key, i) => fallback[key] === i + 1), 'dashboard widget order');
    check(fallback.dashboardLayout === 'auto' && fallback.dashboardFeatured === 'auto',
        'older configurations default to automatic featured card in Spotlight');
    const cards = ['auto', 'weather', 'focus', 'agenda', 'transfers', 'ai', 'files', 'monitor'];
    check(Object.keys(choices.dashboardFeatured).join() === cards.join(), 'featured card IDs');
    for (const dashboardLayout of ['auto', 'grid', 'compact']) {
        for (const dashboardFeatured of cards) {
            saveConfig({dashboardLayout, dashboardFeatured}, path);
            const settings = packet(loadConfig(path)).deepUnpack()[0];
            check(settings.dashboardLayout.unpack() === dashboardLayout &&
                settings.dashboardFeatured.unpack() === dashboardFeatured, 'native layout and featured card');
        }
    }
    saveConfig({dashboardLayout: 'constructor', dashboardFeatured: 'launcher'}, path);
    check(loadConfig(path).dashboardLayout === 'auto' && loadConfig(path).dashboardFeatured === 'auto',
        'invalid layouts and sources revert to automatic');
    const presetName = '上班 / Desk #1';
    const desk = {...defaults, dashboardFeatured:'agenda', dashboardLayout:'compact', dashboardWeather:0,
        dashboardSmart:false, dashboardFocus:7, theme:'mist', weatherCity:'Not stored', weatherEnabled:true,
        dashboardRank:0, calendar:true, calendarFile:'/private/calendar.ics'};
    saveDashboard(presetName, desk, path);
    saveLook(presetName, desk, path);
    const savedDesk = savedDashboards(path).get(presetName);
    check(dashboardKeys.length === 10 && Object.keys(savedDesk).length === 10 &&
        dashboardKeys.every(key => savedDesk[key] === desk[key] && !(key in savedLooks(path).get(presetName))),
        'dashboard stores only the ten layout values, independently of an appearance preset with the same name');
    const before = loadConfig(path);
    saveConfig(savedDesk, path);
    const restored = loadConfig(path);
    check(['theme', 'lightTheme', 'weatherEnabled', 'weatherCity', 'calendar', 'calendarFile', 'dashboardRank']
        .every(key => restored[key] === before[key]) && !packet(restored).print(true).includes('Desk #1'),
        'applying a dashboard cannot enable a source, change navigation or export preset names');
    for (const name of ['2', '3', '4', '5'])
        saveDashboard(name, desk, path);
    let rejected = false;
    try {
        saveDashboard('6', desk, path);
    } catch {
        rejected = true;
    }
    check(rejected && savedDashboards(path).size === 5 && !savedDashboards(path).has('6'),
        'preset capacity enforced in storage');
    saveDashboard(presetName, null, path);
    saveDashboard('6', desk, path);
    check(savedDashboards(path).size === 5 && savedDashboards(path).has('6') &&
        savedLooks(path).has(presetName), 'deleting a dashboard frees a slot and keeps the appearance preset');
    saveLook(presetName, null, path);
    for (const name of savedDashboards(path).keys())
        saveDashboard(name, null, path);
    const profilesFile = new GLib.KeyFile();
    profilesFile.load_from_file(path, GLib.KeyFileFlags.NONE);
    profilesFile.set_string('DashboardLayouts', 'Injected', JSON.stringify({
        dashboardLayout:'grid', dashboardFeatured:'unknown', dashboardFocus:9, dashboardFiles:0.5,
        theme:'mist', weatherEnabled:true, home:'dashboard', filesRank:0,
    }));
    profilesFile.set_string('DashboardLayouts', 'Broken', '{');
    profilesFile.save_to_file(path);
    const sanitized = savedDashboards(path);
    check(sanitized.size === 1 && JSON.stringify(sanitized.get('Injected')) === '{"dashboardLayout":"grid"}',
        'profile validation also runs on manually edited files');
    saveConfig({dashboardLayout:'auto', dashboardFeatured:'auto', dashboardFocus:2}, path);
    saveConfig({idle: 'dashboard', home: 'dashboard', dashboardSmart: false, dashboardRank: 0,
        dashboardAi: -2, dashboardWeather: 99, weatherRainThreshold: 2}, path);
    const board = packet(loadConfig(path)).deepUnpack()[0];
    check(navigation.slice(1).every((key, i) => board[key+'Rank'].unpack() === i+2),
        'first rank change preserves every other new default on reload');
    check(board.idle.unpack() === 'dashboard' && board.home.unpack() === 'dashboard' &&
        !board.dashboardSmart.unpack() && board.dashboardRank.unpack() === 0 && board.dashboardAi.unpack() === 0 &&
        board.dashboardWeather.unpack() === 7 && board.weatherRainThreshold.unpack() === 10,
        'dashboard home, idle, hidden modules and ordering limits');
    check(!fallback.weatherAir && !fallback.weatherRain && fallback.weatherRainThreshold === 70 &&
        fallback.weatherMotion && !fallback.weatherCities, 'extra weather requests and reminders require opt-in');
    check(fallback.weatherEnabled === false && fallback.weatherCity === '' && fallback.weatherLocation === '' && fallback.weatherUnit === 'c' &&
        fallback.weatherRank === 13, 'weather requests require explicit opt-in');
    const weatherLocation = JSON.stringify({query: '东京, 日本', name:'东京', latitude:35.68, longitude:139.69});
    saveConfig({weatherEnabled: true, weatherCity: '东京, 日本', weatherUnit: 'f', weatherRank: 99,
        weatherLocation, idle: 'weather', home: 'weather', weatherRainThreshold: 999}, path);
    const weather = loadConfig(path);
    const native = packet(weather).deepUnpack()[0];
    check(weather.weatherCity === '东京, 日本' && native.weatherEnabled.unpack() && native.weatherRank.unpack() === 13 &&
        native.weatherRainThreshold.unpack() === 100 && native.weatherCityCount.unpack() === 1 &&
        native.weatherUnit.unpack() === 'f' && native.idle.unpack() === 'weather' && native.home.unpack() === 'weather' &&
        weather.weatherLocation === weatherLocation && !('weatherCity' in native || 'weatherLocation' in native ||
            'weatherCities' in native),
        'settings retain the confirmed location locally without forwarding the query or coordinates to GTK');
    const tokyo = JSON.parse(weatherLocation);
    const berlin = {query: 'Berlin', name: 'Berlin', latitude: 52.5207, longitude: 13.4046};
    const weatherCities = JSON.stringify([null, tokyo, berlin, {...berlin, query: '柏林'}, {...tokyo, latitude: 120}]);
    saveConfig({weatherCities}, path);
    const multiple = loadConfig(path);
    check(weatherPlaces(multiple).places.length === 2 && packet(multiple).deepUnpack()[0].weatherCityCount.unpack() === 2,
        'malformed and duplicate records excluded from city count');
    const next = nextWeatherCity(multiple);
    check(next.weatherCity === 'Berlin' && JSON.parse(next.weatherLocation).latitude === 52.52 &&
        nextWeatherCity({...multiple, ...next}).weatherCity === tokyo.query, 'switching wraps and preserves coarse coordinates');
    for (const changes of [{weatherEnabled:false}, {weatherRank:0}, {weatherCity:''}, {weatherLocation:''}]) {
        const state = {...multiple, ...changes};
        check(!nextWeatherCity(state) && packet(state).deepUnpack()[0].weatherCityCount.unpack() === 0,
            'disabled or unconfirmed cities cannot cycle');
    }
    check(!nextWeatherCity({...multiple, weatherCities:'{invalid'}) &&
        !nextWeatherCity({...multiple, weatherCities:'{}'}), 'invalid history preserves only the active city');
    saveConfig({weatherUnit: 'invalid', weatherRank: -1}, path);
    check(loadConfig(path).weatherUnit === 'c' && loadConfig(path).weatherRank === 0, 'validate weather units and rank');
    check(Object.keys(choices.followMode).join() === 'fixed,pointer,window,summon',
        'summon is added without reordering existing display modes');
    for (const [followMode, followDelay, expected] of [
        ['fixed', 20, 80], ['window', 405, 405], ['summon', 2000, 1000], ['pointer', 185, 185],
    ]) {
        saveConfig({followMode, followDelay}, path);
        const state = loadConfig(path);
        check(state.followMode === followMode && state.followDelay === expected &&
            state.edgeDelay === defaults.edgeDelay && state.hover === defaults.hover,
            'display behavior and independent pointer dwell ' + followMode);
    }
    saveConfig({followMode:'pointer',magnet:'strong',liquidTone:'airy',liquidBlur:90,spectrum:true,
        spectrumStyle:'wave',launcherApps:'one.desktop,two.desktop'},path);
    const live = loadConfig(path);
    const options = packet(live).deepUnpack()[0];
    check(live.followMode==='pointer' && live.magnet==='strong' && live.liquidBlur===48 &&
        options.spectrum.unpack() && options.spectrumStyle.unpack()==='wave' && options.liquidTone.unpack()==='airy' &&
        !options.launcherApps, 'native options and Shell-local application IDs');
    saveLook('Liquid',live,path);
    const preset = savedLooks(path).get('Liquid');
    check(!('weatherEnabled' in preset || 'weatherCity' in preset || 'weatherLocation' in preset ||
        'weatherCities' in preset || 'weatherAir' in preset || 'weatherRain' in preset || 'dashboardSmart' in preset),
        'appearance presets cannot enable weather or copy a city');
    check(preset.liquidTone==='airy' && preset.spectrumStyle==='wave' &&
        !('spectrum' in preset || 'launcherApps' in preset || 'followMode' in preset || 'followDelay' in preset),
        'visual presets skip audio capture and display behavior');
    for (const spectrumStyle of ['particles', 'liquid']) {
        saveConfig({spectrumStyle, spectrum: false}, path);
        const settings = loadConfig(path);
        const visual = packet(settings).deepUnpack()[0];
        check(visual.spectrumStyle.unpack() === spectrumStyle && !visual.spectrum.unpack(),
            'switching styles must not enable output capture: ' + spectrumStyle);
        saveLook('Spectrum', settings, path);
        const style = savedLooks(path).get('Spectrum');
        check(style.spectrumStyle === spectrumStyle && !('spectrum' in style),
            'preserve only the spectrum style in presets: ' + spectrumStyle);
    }
    saveConfig({spectrumStyle:'constructor',liquidTone:'bad',followMode:'unknown',magnet:'bad'},path);
    const invalid=loadConfig(path);
    check(invalid.followMode==='fixed' && invalid.spectrumStyle==='bars' && invalid.magnet==='normal' && invalid.liquidTone==='mist','invalid values');
    check(fallback.language==='system' && fallback.aiLayout==='rings' && !fallback.aiSummary && !fallback.aiAlerts, 'new defaults');
    check(resolveLanguage('system','zh_HK.UTF-8')==='zh-TW' && resolveLanguage('system','ja_JP')==='ja' &&
        resolveLanguage('system','de_DE')==='en' && resolveLanguage('zh-CN','en')==='zh-CN','language fallback');
    check(translator('en')('设置')==='Settings' && translator('ko')('设置')==='설정','translated labels');
    check(fallback.layout === 'inline' && fallback.effect === 'ripple', 'clock defaults');
    check(fallback.edgeHover && fallback.edgeDelay === 260 && fallback.edgeWidth === 168, 'top edge defaults');
    check(!('edgeHover' in saved || 'edgeDelay' in saved || 'edgeWidth' in saved),
        'appearance presets leave edge gestures alone');
    saveConfig({edgeHover: false, edgeDelay: 30, edgeWidth: 777}, path);
    const edge = loadConfig(path);
    check(!edge.edgeHover && edge.edgeDelay === 100 && edge.edgeWidth === 400 &&
        edge.clockHover && edge.hover === 150, 'edge limits are independent of clock hover');
    saveConfig({edgeDelay: 1500, edgeWidth: 12}, path);
    check(loadConfig(path).edgeDelay === 1000 && loadConfig(path).edgeWidth === 80, 'opposite edge limits');
    check(packet(fallback).deepUnpack()[0].inline.unpack(), 'primary integration');
    const blocked = packet({...fallback, blockApps: ' WEIXIN.desktop, DingDing.desktop '}).deepUnpack()[0];
    check(blocked.hideWechat.unpack() && blocked.hideDing.unpack(), 'tray and banner filters honor the same aliases');
    check(!packet(fallback, false).deepUnpack()[0].inline.unpack(), 'no clock on second monitor');
    check(fallback.glow === 0.6 && !fallback.summary && fallback.connector === '', 'defaults');
    GLib.file_set_contents(path, '[Island]\nscale=9\nhover=-500\nonline=false\n# keep\ncustom=hello\n[Scale DP-2]\nextra=preserved\n');
    const old = loadConfig(path);
    check(!old.online && old.scale === 1.6 && old.hover === 0, 'old config and limits');
    check(old.followMode === 'fixed' && old.followDelay === 185, 'legacy settings preserve the original pointer delay');
    check(old.edgeHover && old.edgeDelay === 260 && old.edgeWidth === 168, 'old configurations inherit top edge defaults');
    saveConfig({summary: true, radius: 34, connector: 'DP-2', layout: 'stacked', effect: 'jelly'}, path);
    const config = loadConfig(path);
    check(config.connector === 'DP-2' && config.summary && !config.online, 'merge');
    check(config.idle==='monitor','old summary migrates to idle selector');
    const raw = new TextDecoder().decode(GLib.file_get_contents(path)[1]);
    check(raw.includes('custom=hello') && raw.includes('# keep'), 'keep unrelated settings');
    const wire = packet(config);
    check(wire.get_type_string() === '(a{sv})', 'variant signature');
    const [dict] = wire.deepUnpack();
    check(!dict.inline.unpack() && dict.effect.unpack() === 'jelly', 'stacked with animation');
    saveConfig({layout: 'unknown', effect: 'constructor'}, path);
    check(loadConfig(path).layout === 'inline' && loadConfig(path).effect === 'ripple', 'unknown choices');
    check(dict.summary.unpack() === true && dict.radius.unpack() === 34, 'typed settings');
    saveConfig({language:'ja',aiLayout:'list',aiThreshold:120,ClaudeManual:true,ClaudePercent:70},path);
    const languages=packet(loadConfig(path)).deepUnpack()[0];
    check(languages.language.unpack()==='ja' && languages.aiLayout.unpack()==='list' &&
        languages.ClaudeManual.unpack() && languages.ClaudePercent.unpack()===70 &&
        languages.aiThreshold.unpack()===100 && languages.ChatGPTEnabled.unpack(),'usage configuration');
    saveConfig({language:'invalid',aiLayout:'unknown'},path);
    check(loadConfig(path).language==='system' && loadConfig(path).aiLayout==='rings','invalid settings');
    saveConfig({idle:'hidden',filesRank:0,monitorRank:2,home:'last',clipboard:false,ChatGPTThreshold:72},path);
    const updated=packet(loadConfig(path)).deepUnpack()[0];
    check(!updated.summary.unpack() && !updated.aiSummary.unpack() && updated.filesRank.unpack()===0 &&
        updated.home.unpack()==='last' && updated.ChatGPTThreshold.unpack()===72,'explicit idle choice, visibility and thresholds');
    const screens = [{index: 0}, {index: 1}];
    const primary = screens[1];
    check(selectMonitor(screens, primary, '', () => 0) === primary, 'primary');
    check(selectMonitor(screens, primary, 'DP-2', () => 0) === screens[0], 'secondary');
    check(selectMonitor(screens, primary, 'DP-2', () => -1) === primary, 'unplug');
    const mixed = [{index: 7}, {index: 0}, {index: 4}];
    check(selectMonitor(mixed, mixed[2], 'DP-2', () => 0) === mixed[1] &&
        selectMonitor(mixed, mixed[2], 'DP-2', () => 7) === mixed[0] &&
        selectMonitor(mixed, mixed[2], 'DP-2', () => 1) === mixed[2],
        'Mutter indices can be sparse and need not match the monitor array order');
    const legacyScreens = [{}, {}];
    check(selectMonitor(legacyScreens, legacyScreens[1], 'DP-2', () => 0) === legacyScreens[0] &&
        selectMonitor(legacyScreens, legacyScreens[1], 'DP-2', () => 3) === legacyScreens[1],
        'index-free monitor arrays still use the connector position');
    check(selectMonitor([{}, ...mixed], mixed[2], 'DP-2', () => 0) === mixed[1],
        'an explicit monitor index wins over an index-free positional entry');
    saveConfig({scale: 1.2, compactScale: 0.9, displayScales: {
        'DP-2': {scale: 1.4, noticeScale: 0.7},
        'HDMI-2': {scale: 1.3, compactScale: 1.65},
    }}, path);
    const profiles = loadConfig(path);
    const active = {index: 1, width: 1280, height: 800};
    const secondary = {index: 0, width: 800, height: 600};
    let connectors = {'HDMI-2': 1, 'DP-2': 0};
    const lookup = id => connectors[id] ?? -1;
    const monitorSettings = (m, top = 0) => displaySettings(profiles, m, top, lookup);
    const dp = monitorSettings(secondary);
    check(dp.scale === 1.4 && dp.compactScale === 0.9 && dp.noticeScale === 0.85,
        'independent override and inherited compact size');
    check(dp.availableWidth === 720 && dp.availableHeight === 510, 'auto-fit uses logical pixels');
    connectors['DP-2'] = -1;
    const fallbackScreen = selectMonitor([secondary, active], active, 'DP-2', lookup);
    const hdmi = packet(monitorSettings(fallbackScreen, 32)).deepUnpack()[0];
    check(hdmi.scale.unpack() === 1.3 && hdmi.compactScale.unpack() === 1.6 &&
        hdmi.availableHeight.unpack() === Math.floor(768 * .85) && !hdmi.displayScales,
        'unplug uses the actual primary display and keeps profiles out of D-Bus');
    connectors = {'HDMI-2': 0, 'DP-2': 1};
    check(monitorSettings(active).scale === 1.4, 'reconnect after a change in monitor indices');
    const fixed = displaySettings({...profiles, autoFit: false}, secondary, 30, () => -1);
    check(fixed.scale === 1.2 && fixed.availableWidth === 800 && fixed.availableHeight === 570,
        'without extra margins the display is still a hard limit');
    saveConfig(defaults, path);
    check(!Object.keys(loadConfig(path).displayScales).length, 'reset removes per-display overrides');
    check(new TextDecoder().decode(GLib.file_get_contents(path)[1]).includes('extra=preserved'),
        'reset preserves unrelated display settings');
    const loop = new GLib.MainLoop(null, false);
    let current = null;
    const stop = watchConfig(data => {
        current = data;
        loop.quit();
    }, path);
    const guard = GLib.timeout_add(GLib.PRIORITY_DEFAULT, 1500, () => {
        loop.quit();
        return GLib.SOURCE_REMOVE;
    });
    saveConfig({scale: 1.1}, path);
    saveConfig({scale: 1.15, connector:'DP-2', followMode:'summon', followDelay:310,
        displayScales:{'DP-2':{scale:1.3}, 'HDMI-2':{compactScale:1.15}},
        dashboardLayout:'grid', dashboardFeatured:'focus', dashboardFiles:1,
        motionProfile:'snappy', fluidSplit:false}, path);
    loop.run();
    stop();
    check(current?.scale === 1.15 && current.dashboardLayout === 'grid' &&
        current.dashboardFeatured === 'focus' && current.dashboardFiles === 1, 'live reload includes dashboard edits');
    check(current.motionProfile === 'snappy' && !current.fluidSplit && current.duet,
        'live reload includes motion settings independently of the dual layout');
    check(current.connector === 'DP-2' && current.followMode === 'summon' && current.followDelay === 310 &&
        current.displayScales['DP-2'].scale === 1.3 && current.displayScales['HDMI-2'].compactScale === 1.15,
        'live reload keeps both saved display profiles with the startup display');
    GLib.source_remove(guard);
    print('Configuration, live reload and monitor tests passed');
} finally {
    Gio.File.new_for_path(path).delete(null);
    Gio.File.new_for_path(dir).delete(null);
}
