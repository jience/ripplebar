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
        requests[1].includes('forecast_days=3&timezone=auto'), 'rounded coordinates and local days');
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
