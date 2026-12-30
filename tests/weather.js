// Synthetic locations and responses only. No network, GeoClue or user settings.
import {Weather} from '../extension/weather.js';

function check(ok, message) {
    if (!ok)
        throw new Error(message);
}

const city = {name: '北京', latitude: 39.9045, longitude: 116.407};
const forecast = {
    current: {
        temperature_2m: -1.2, apparent_temperature: -7.4, relative_humidity_2m: 80,
        wind_speed_10m: 14.6, weather_code: 71, is_day: 0,
    },
    daily: {
        weather_code: [71, 3, 0], temperature_2m_min: [-5, -3, 1],
        temperature_2m_max: [2, 4, 7], precipitation_probability_max: [80, 20, 0],
    },
};
const config = {weatherCity: ' 北京，CN ', weatherEnabled: true, weatherRank: 12, language: 'zh-CN'};
const messages = [], requests = [];
let now = 1_800_000_000;
let location, changed, pending, respond = () => forecast;
const weather = new Weather((...args) => messages.push(args), {
    now: () => now,
    saved(callback) {
        changed = callback;
        return {read: async () => location, destroy() {changed = null;}};
    },
    async get(url, cancel) {
        requests.push(url);
        if (url.startsWith('https://geocoding-api.open-meteo.com/'))
            return {results: url.includes('Unknown') ? [] : [city]};
        return respond(cancel);
    },
});
function status(expected) {
    const [kind, state, payload] = messages.at(-1);
    check(kind === 'weather' && state === expected, `expected ${expected}, got ${state}`);
    check((payload.length > 0) === ['ok', 'stale'].includes(state), 'payload only for forecasts');
    return payload;
}
try {
    weather.configure({});
    weather.configure({...config, weatherRank: 0});
    weather.pause(true);
    weather.configure(config);
    weather.refresh();
    check(!requests.length && !changed && !messages.length, 'disabled, hidden or paused before configure');
    const startup = weather.pause(false);
    status('loading');
    await startup;
    const cached = status('ok');
    check(cached === '北京\t1800000000\t-1.2\t-7.4\t80\t14.6\t71\t0\t71\t-5\t2\t80\t3\t-3\t4\t20\t0\t1\t7\t0',
        'current conditions and three days in wire order');
    check(requests[0].includes('name=%E5%8C%97%E4%BA%AC%2CCN&count=1&language=zh'), 'escaped localized city');
    check(requests[1].includes('latitude=39.90&longitude=116.41') &&
        requests[1].includes('forecast_days=4&timezone=auto'), 'rounded coordinates and one spare local day');
    check(weather.timer && !weather.pending && !weather.deadline, 'scheduled update');
    weather.refresh();
    weather.configure({...config, weatherUnit: 'f'});
    weather.pause(true);
    status('off');
    check(!weather.timer, 'pause stops updates');
    now += 60;
    await weather.pause(false);
    check(status('ok') === cached && requests.length === 2, 'fresh cache, throttling and local units');
    respond = () => {throw new Error('offline');};
    await weather.refresh();
    check(status('stale') === cached && requests.length === 3, 'reuse coordinates and retain stale forecast');
    now += 6 * 3600;
    await weather.refresh();
    status('error');
    await weather.configure({...config, weatherCity: 'Unknown'});
    status('not-found');
    check(requests.length === 5, 'no request for an unknown city after geocoding');
    await weather.configure({...config, weatherCity: 'bad\nname'});
    status('not-found');
    await weather.configure({...config, weatherCity: 'a'.repeat(81)});
    status('not-found');
    await weather.configure({...config, weatherCity: ''});
    status('no-city');
    check(requests.length === 5, 'invalid or missing saved city never falls back to IP lookup');
    location = {...city, latitude: 100};
    await changed();
    status('error');
    location = {...city, name: 'Bad\tCity'};
    await changed();
    status('error');
    location = city;
    respond = () => forecast;
    await changed();
    status('ok');
    check(requests.length === 6 && requests.at(-1).startsWith('https://api.open-meteo.com/'),
        'saved city skips geocoding');
    now += 1801;
    weather.pause(true);
    await weather.pause(false);
    check(requests.length === 7, 'expired cache refreshed on resume');
    respond = cancel => new Promise(resolve => {pending = {resolve, cancel};});
    const loading = weather.configure(config);
    await Promise.resolve();
    status('loading');
    check(!changed && pending && !pending.cancel.is_cancelled(), 'new city discards prior data and watcher');
    await weather.configure({...config, weatherCity: 'Unknown'});
    check(pending.cancel.is_cancelled(), 'cancel previous city');
    pending.resolve(forecast);
    await loading;
    status('not-found');
    const locking = weather.configure(config);
    await Promise.resolve();
    weather.pause(true);
    pending.resolve(forecast);
    await locking;
    status('off');
    check(!weather.timer && !weather.deadline, 'late completion after pause does not restart timers');
    respond = () => ({...forecast, current: {...forecast.current, is_day: 2}});
    await weather.pause(false);
    status('error');
    now += 31;
    respond = () => ({...forecast, daily: {...forecast.daily, precipitation_probability_max: [0, null, 4]}});
    await weather.refresh();
    status('error');
    now += 31;
    respond = () => ({...forecast, current: {...forecast.current, wind_speed_10m: 501}});
    await weather.refresh();
    status('error');
    now += 31;
    respond = () => ({...forecast, current: {...forecast.current, apparent_temperature: -121}});
    await weather.refresh();
    status('error');
    weather.configure({...config, weatherEnabled: false});
    status('off');
    check(!weather.timer && !weather.cache && !weather.place, 'disabling forgets locations and forecasts');
    const ending = weather.configure(config);
    weather.destroy();
    const count = messages.length;
    await ending;
    check(count === messages.length && !weather.timer, 'no delivery or restart after destroy');
} finally {
    weather.destroy();
}
print('Weather location, consent, validation, caching, cancellation and cleanup passed');

let onNetwork, available = true, unavailable = true;
const retries = [], delays = [], reports = [];
const fixed = {...config, weatherCity: 'Paris', weatherLocation: JSON.stringify({
    query: 'Paris', name: 'Paris', admin1: 'Texas', country: 'United States', latitude: 33.661, longitude: -95.556,
})};
const pinned = new Weather((kind, state, value) => reports.push([state, value]), {
    now: () => now,
    async get(url) {
        retries.push(url);
        if (unavailable)
            throw new Error('offline');
        return forecast;
    },
    network: () => ({
        get network_available() {return available;},
        connect(signal, fn) {
            check(signal === 'notify::network-available' && !onNetwork, 'one network watcher');
            onNetwork = fn;
            return 10;
        },
        disconnect(id) {
            check(id === 10 && onNetwork, 'disconnect active watcher');
            onNetwork = null;
        },
    }),
});
pinned._schedule = delay => delays.push(delay);
try {
    pinned.configure({...fixed, weatherLocation: '{"query":"Paris"}'});
    await pinned.refresh();
    check(!retries.length && reports.at(-1)[0] === 'no-city' && !onNetwork,
        'a pending choice saved offline never loads the first result automatically');
    await pinned.configure(fixed);
    check(retries.length === 1 && retries[0].includes('forecast?latitude=33.66&longitude=-95.56'),
        'chosen coordinates go directly to the forecast API');
    check(reports.at(-1)[0] === 'error' && delays.at(-1) === 60, 'initial error retries in one minute');
    now += 10;
    onNetwork();
    check(delays.at(-1) === 20, 'network recovery respects manual rate limiting');
    now += 20;
    await pinned.refresh();
    check(delays.at(-1) === 180, 'continued failure backs off');
    available = false;
    onNetwork();
    check(delays.at(-1) === 180, 'network unavailable does not restart polling');
    available = true;
    pinned.pause(true);
    now += 35;
    onNetwork();
    check(delays.at(-1) === 180 && retries.length === 2, 'locked session ignores network changes');
    unavailable = false;
    await pinned.pause(false);
    check(delays.at(-1) === 1800 && reports.at(-1)[0] === 'ok', 'success restores normal polling');
    await pinned.configure({...fixed, language: 'ja', weatherUnit: 'f'});
    check(retries.length === 3 && reports.at(-1)[1].startsWith('Paris\t'), 'language change preserves city');
    now += 60;
    unavailable = true;
    await pinned.refresh();
    check(delays.at(-1) === 60 && reports.at(-1)[0] === 'stale', 'cache retained through a new outage');
    now += 35;
    onNetwork();
    check(delays.at(-1) === 1, 'reconnection schedules a quick recovery');
    await pinned.configure({...fixed, weatherLocation: JSON.stringify({
        query: 'Paris', name: 'Paris', latitude: 48.86, longitude: 2.35,
    })});
    check(retries.at(-1).includes('latitude=48.86&longitude=2.35') && reports.at(-1)[0] === 'error',
        'same-name location change cannot reuse the previous forecast');
    await pinned.configure({...fixed, weatherCity: 'London'});
    check(retries.at(-1).includes('search?name=London'), 'manual edit ignores old coordinates');
    pinned.configure({...fixed, weatherRank: 0});
    check(!onNetwork && !pinned.place && !pinned.cache && !pinned.pending, 'disable clears selected city and watcher');
} finally {
    pinned.destroy();
}
print('Confirmed city, same-name changes, network recovery and pause passed');

// The 24-hour view uses the requested city's wall clock, not the desktop zone.
const start = Date.UTC(2027, 0, 15, 8, 30) / 1000;
function detailed(at = start) {
    const slots = Array.from({length: 38}, (_, i) => Math.floor(at / 3600) * 3600 + (i - 2) * 3600);
    return {
        ...forecast,
        timezone: 'Asia/Kolkata',
        utc_offset_seconds: 19800,
        daily: {...forecast.daily, sunrise: [start - 27900], sunset: [start + 15000]},
        hourly: {
            time: slots, temperature_2m: slots.map((_, i) => i - 4.5),
            weather_code: slots.map(() => 61), is_day: slots.map((_, i) => i < 7 ? 1 : 0),
            precipitation_probability: slots.map((_, i) => i === 3 ? 70 : 93),
            rain: slots.map(() => 0.2), showers: slots.map(() => 0),
        },
    };
}

const fresh = {...fixed, weatherLocation: JSON.stringify({
    query: 'Paris', name: 'Paris', latitude: 48.86, longitude: 2.35,
})};
const enriched = {...fresh, weatherAir:true, weatherRain:true, weatherRainThreshold:70};
let airResult = async () => ({current:{us_aqi:44.5}}), nextForecast = detailed(), allowed = true;
const calls = [], output = [];
now = start;
const extended = new Weather((kind, id, data) => output.push({kind,id,data}), {
    now: () => now, canAlert: () => allowed,
    network: () => ({connect: () => 1, disconnect() {}}),
    get(url, cancel) {
        calls.push(url);
        if (url.startsWith('https://air-quality-api.open-meteo.com/'))
            return airResult(cancel);
        return Promise.resolve(nextForecast);
    },
});
const filter = kind => output.filter(msg => msg.kind === kind);
const details = () => filter('forecast').at(-1).data.split('\t');
const refresh = async () => {
    now += 32;
    await extended.refresh();
    await Promise.resolve();
};
try {
    await extended.configure(fresh);
    check(calls.length === 1 && calls[0].includes('timeformat=unixtime') &&
        calls[0].includes('hourly=') && calls[0].includes('sunrise,sunset'), 'one request for daily and hourly data');
    check(filter('weather').at(-1).data.split('\t').length === 20, 'legacy weather fields retained');
    check(filter('forecast').at(-1).id === String(now) && details().length === 124 &&
        details().slice(0,9).join(',') === '19800,06:15,18:10,-,14:30,-1.5,61,70,1' &&
        details().at(-5) === '13:30', 'city timezone and exactly the next 24 hours');
    check(!filter('rain').length && !calls[0].includes('minutely_15'), 'rain and air require explicit opt-in');
    await extended.configure(enriched);
    await Promise.resolve();
    check(calls.length === 2 && calls[1].includes('air-quality-api.open-meteo.com/v1/air-quality?latitude=48.86&longitude=2.35') &&
        calls[1].includes('current=us_aqi') && details()[3] === '45', 'air quality is independently enabled');
    await extended.configure({...enriched, weatherAir:false});
    check(details()[3] === '-' && calls.length === 2, 'disabling AQI clears data without a forecast request');
    allowed = false;
    await refresh();
    check(!filter('rain').length, 'do not disturb suppresses alerts');
    allowed = true;
    nextForecast.minutely_15 = {time:[now+900,now+1800,now+2700,now+3600,now+4500],
        rain:[0,0,0,0,1],showers:[0,0,0,0,0]};
    await refresh();
    check(!filter('rain').length, 'an event outside the coming hour does not qualify');
    nextForecast.minutely_15.showers[0] = 0.2;
    await refresh();
    check(filter('rain').length === 1 && filter('rain')[0].id === 'Paris' &&
        filter('rain')[0].data === '70', 'a near-term shower at threshold alerts once');
    extended.acknowledgeRain(String(now));
    await refresh();
    check(filter('rain').length === 1, 'refresh deduplicates an accepted rain alert');
    extended.pause(true);
    await extended.pause(false);
    check(filter('rain').length === 1 && output.at(-1).kind === 'forecast', 'cached delivery never alerts');
    now += 3600;
    nextForecast = detailed(now);
    nextForecast.hourly.rain.fill(0);
    await refresh();
    check(filter('rain').length === 1, 'high probability without predicted rain is silent');
    nextForecast.hourly.rain.fill(0.2);
    await extended.configure({...enriched, weatherAir:false, weatherRainThreshold:90});
    await refresh();
    check(filter('rain').length === 1, 'threshold changes without refetching or using future hours');
    await extended.configure({...enriched, weatherAir:false});
    await refresh();
    check(filter('rain').length === 2, 'hourly fallback after the quiet period');
    nextForecast = null;
    await refresh();
    check(output.at(-2).id === 'stale' && output.at(-1).kind === 'forecast' && filter('rain').length === 2,
        'outage preserves hourly data and suppresses alerts');
    nextForecast = detailed(now);
    nextForecast.hourly.temperature_2m[5] = NaN;
    await refresh();
    check(filter('weather').at(-1).id === 'ok' && details().length === 4, 'invalid hour preserves daily conditions');
    nextForecast = detailed(now);
    nextForecast.hourly.precipitation_probability[3] = null;
    nextForecast.daily.sunrise = [null];
    await refresh();
    check(details().length === 124 && details()[1] === '-' && details()[7] === '-', 'missing optional values are explicit');
    now = Date.UTC(2027, 2, 14, 5, 30) / 1000;
    nextForecast = {...detailed(now), timezone:'America/New_York', utc_offset_seconds:-18000};
    await refresh();
    check(details()[4] === '01:00' && details()[9] === '03:00', 'hourly labels follow DST changes');
    airResult = async () => {throw new Error('no air forecast');};
    await extended.configure(enriched);
    await refresh();
    check(details()[3] === '-' && filter('weather').at(-1).id === 'ok', 'air quality failure leaves weather intact');
    const airRequests = [];
    airResult = cancel => new Promise(resolve => airRequests.push({cancel,resolve}));
    await refresh();
    check(filter('weather').at(-1).id === 'ok' && details()[3] === '-', 'air request does not block the main result');
    await extended.configure({...enriched,weatherLocation:fixed.weatherLocation});
    check(airRequests[0].cancel.is_cancelled(), 'switching cities cancels previous AQI request');
    airRequests[0].resolve({current:{us_aqi:133}});
    await Promise.resolve();
    check(details()[3] === '-', 'same-second response from a previous city is ignored');
    extended.pause(true);
    check(airRequests[1].cancel.is_cancelled(), 'pause stops independent AQI');
    const length = output.length;
    airRequests[1].resolve({current:{us_aqi:77}});
    await Promise.resolve();
    check(output.length === length, 'no late data after privacy lock');
    await extended.pause(false);
    const stillLoading = airRequests.at(-1);
    await extended.configure({...enriched, weatherLocation:fixed.weatherLocation, weatherAir:false});
    check(stillLoading.cancel.is_cancelled(), 'disabling air quality aborts an unfinished request');
    stillLoading.resolve({current:{us_aqi:102}});
    await Promise.resolve();
    check(details()[3] === '-', 'disabling AQI also drops its late result');
    now += 3600;
    nextForecast = {...detailed(now), timezone:'Invalid/Zone',utc_offset_seconds:20700};
    extended.canAlert = () => {throw Error('notification settings unavailable');};
    const before = filter('rain').length;
    await refresh();
    check(details()[4] === '12:45' && filter('weather').at(-1).id === 'ok' && filter('rain').length === before,
        'unavailable timezone falls back to a fractional offset and alert failures stay isolated');
} finally {
    extended.destroy();
}
print('Hourly forecasts, local sun times, optional AQI and rain alert gating passed');

const rainConfig = {...enriched, weatherAir:false};
const offered = [];
const alerts = new Weather((kind, name) => {
    if (kind === 'rain')
        offered.push(name);
}, {
    now: () => now, canAlert: () => true,
    network: () => ({connect: () => 1, disconnect() {}}),
    get: async () => detailed(now),
});
try {
    now = start;
    await alerts.configure(rainConfig);
    alerts.acknowledgeRain(String(now - 1));
    alerts.acknowledgeRain(now);
    now += 60;
    await alerts.refresh();
    check(offered.length === 2, 'a blocked alert and mismatched acknowledgments do not consume the quiet hour');
    const second = String(now);
    alerts.pause(true);
    await alerts.pause(false);
    alerts.acknowledgeRain(second);
    now += 60;
    await alerts.refresh();
    alerts.acknowledgeRain(second);
    check(offered.length === 3 && !alerts.rainAlerts.size, 'pause and replacement discard pending acknowledgments');
    const stamp = String(now);
    now += 2;
    alerts.acknowledgeRain(stamp);
    const other = {...rainConfig, weatherLocation:fixed.weatherLocation};
    await alerts.configure(other);
    check(offered.length === 4, 'another city with the same name has its own quiet period');
    alerts.acknowledgeRain(String(now));
    now += 3599;
    await alerts.configure(rainConfig);
    check(offered.length === 4, 'the quiet hour starts on acceptance, not on proposal');
    now += 31;
    await alerts.refresh();
    check(offered.length === 5, 'another alert is possible after an hour');
    await alerts.configure(other);
    alerts.acknowledgeRain(String(now));
    check(offered.length === 5 && !alerts.rainAlerts.size, 'same-second city switch cannot misapply a late receipt');
} finally {
    alerts.destroy();
}
print('Rain acknowledgments, privacy and per-city quiet periods passed');

const midnight = Date.UTC(2027, 0, 15, 18, 30) / 1000; // 00:00 in Kolkata
const rolling = detailed(midnight);
rolling.daily = {
    time:[midnight - 86400, midnight, midnight + 86400, midnight + 172800],
    weather_code:[71, 3, 0, 1], temperature_2m_min:[-5, -3, 1, 2],
    temperature_2m_max:[2, 4, 7, 8], precipitation_probability_max:[80, 20, 0, 5],
    sunrise:[midnight - 64800, midnight + 22500], sunset:[midnight - 21600, midnight + 66600],
};
rolling.hourly.time = rolling.hourly.time.map(t => t + 1800);
const replay = [];
let wake, requestsMade = 0;
const clock = new Weather((kind, id, data) => replay.push({kind, id, data:data.split('\t')}), {
    now: () => now, network: () => ({connect: () => 1, disconnect() {}}),
    async get() {
        if (++requestsMade > 1)
            throw Error('offline');
        return rolling;
    },
});
clock._arm = (seconds, run) => {wake = {seconds,run};};
try {
    now = midnight - 300;
    await clock.configure(fresh);
    const fetched = String(now);
    check(wake.seconds === 300 && replay.at(-2).data[8] === '71' && replay.at(-1).data[1] === '06:00' &&
        replay.at(-1).data[4] === '00:00', 'a local midnight arrives before the next scheduled poll');
    now = midnight;
    wake.run();
    const tomorrow = replay.at(-2).data;
    check(tomorrow.length === 20 && tomorrow[1] === fetched &&
        tomorrow.slice(8).join(',') === '3,-3,4,20,0,1,7,0,1,2,8,5', 'advance all three days without changing the stamp');
    check(replay.at(-1).id === fetched && replay.at(-1).data.slice(1,5).join(',') === '06:15,18:30,-,01:00' &&
        wake.seconds === 1500 && requestsMade === 1, 'advance sun and hour labels locally without delaying a poll');
    clock.pause(true);
    now += 300;
    await clock.pause(false);
    check(requestsMade === 1 && replay.at(-2).data[8] === '3', 'resume replays the new local day');
    now = midnight + 3580;
    await clock.refresh();
    check(wake.seconds === 20 && replay.at(-2).id === 'stale' && replay.at(-2).data[8] === '3',
        'a stale forecast retains the correct local day');
    now += 20;
    wake.run();
    check(requestsMade === 2 && wake.seconds === 40 && replay.at(-2).id === 'stale' &&
        replay.at(-1).data[4] === '02:00', 'hourly view advances offline without changing retry backoff');
} finally {
    clock.destroy();
}
print('Local day and hourly rollover without extra weather requests passed');
