// Open-Meteo is opt-in. Only explicit city choices are stored in preferences.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {resolveLanguage} from './i18n.js';

const INTERVAL = 30 * 60;
const MAX_AGE = 6 * 60 * 60;
const RETRY = [60, 180, 600, INTERVAL];
const CURRENT = 'temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day';
const DAILY = 'weather_code,temperature_2m_min,temperature_2m_max,precipitation_probability_max,sunrise,sunset';
const HOURLY = 'temperature_2m,weather_code,precipitation_probability,is_day,rain,showers';
const unsafeText = /[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u;

export function validCity(value) {
    return typeof value === 'string' && !!value.trim() && !unsafeText.test(value) && [...value].length <= 80;
}

function cityQuery(value) {
    return value.trim().replaceAll('，', ',');
}

function searchURL(city, language, count) {
    return 'https://geocoding-api.open-meteo.com/v1/search?name=' + encodeURIComponent(cityQuery(city)) +
        '&count=' + count + '&language=' + resolveLanguage(language).slice(0, 2);
}

// Strip unused API metadata and persist only the precision used for forecasts.
function cityChoice(place) {
    if (!validCity(place?.name) || !Number.isFinite(place.latitude) || Math.abs(place.latitude) > 90 ||
        !Number.isFinite(place.longitude) || Math.abs(place.longitude) > 180)
        return null;
    return {
        name: place.name.trim(),
        admin1: validCity(place.admin1) ? place.admin1.trim() : '',
        country: validCity(place.country) ? place.country.trim() : '',
        latitude: Number(place.latitude.toFixed(2)),
        longitude: Number(place.longitude.toFixed(2)),
    };
}

export async function searchCities(city, language, request, get = getJSON) {
    if (!validCity(city))
        return [];
    const response = await get(searchURL(city, language, 8), request);
    request.set_error_if_cancelled();
    const locations = new Map();
    for (const result of (response.results ?? []).slice(0, 8)) {
        const place = cityChoice(result);
        if (place) {
            const key = place.latitude + ',' + place.longitude;
            if (!locations.has(key))
                locations.set(key, place);
        }
    }
    return [...locations.values()];
}

// A query without a choice was saved offline. Never resolve it to a guessed
// first result. A legacy city-only configuration retains its old behavior.
export function selectedCity({weatherCity, weatherLocation}) {
    if (!validCity(weatherCity) || !weatherLocation || weatherLocation.length > 2048)
        return null;
    try {
        const record = JSON.parse(weatherLocation);
        if (record.query === weatherCity)
            return cityChoice(record) ?? {};
    } catch {
        // Ignore malformed metadata and never reuse coordinates with another name.
    }
    return null;
}

// Do not promisify shared GI prototypes inside GNOME Shell.
async function getJSON(url, cancel) {
    const {default: Soup} = await import('gi://Soup?version=3.0');
    cancel.set_error_if_cancelled();
    const session = new Soup.Session({timeout: 12, user_agent: 'RippleBar (GNOME Shell)'});
    const message = Soup.Message.new('GET', url);
    message.add_flags(Soup.MessageFlags.NO_REDIRECT);
    try {
        const stream = await new Promise((resolve, reject) => {
            session.send_async(message, GLib.PRIORITY_DEFAULT, cancel, (s, result) => {
                try {
                    resolve(s.send_finish(result));
                } catch (e) {
                    reject(e);
                }
            });
        });
        if (message.get_status() !== Soup.Status.OK)
            throw new Error('Weather request failed');
        // Bound the *decoded* body even when the server uses gzip or chunked HTTP.
        const body = new Uint8Array(65536);
        let offset = 0;
        while (true) {
            const bytes = await new Promise((resolve, reject) => {
                stream.read_bytes_async(8192, GLib.PRIORITY_DEFAULT, cancel, (s, result) => {
                    try {
                        resolve(s.read_bytes_finish(result));
                    } catch (e) {
                        reject(e);
                    }
                });
            });
            if (!bytes.get_size())
                return JSON.parse(new TextDecoder().decode(body.subarray(0, offset)));
            if (offset + bytes.get_size() > body.length)
                throw new Error('Oversized weather response');
            body.set(bytes.get_data(), offset);
            offset += bytes.get_size();
        }
    } finally {
        session.abort();
    }
}

// Use only the city's saved coordinates. Never request GeoClue or infer a city by IP.
function savedLocation(changed) {
    const schema = Gio.SettingsSchemaSource.get_default()?.lookup('org.gnome.shell.weather', true);
    if (!schema?.has_key('locations'))
        return null;
    const settings = new Gio.Settings({settings_schema: schema});
    const id = settings.connect('changed::locations', changed);
    return {
        destroy: () => settings.disconnect(id),
        async read() {
            const [first] = settings.get_value('locations').deepUnpack();
            if (!first)
                return null;
            try {
                const {default: GWeather} = await import('gi://GWeather?version=4.0');
                const city = GWeather.Location.get_world().deserialize(first);
                if (city?.has_coords()) {
                    const [latitude, longitude] = city.get_coords();
                    return {name: city.get_city_name() || city.get_name(), latitude, longitude};
                }
            } catch {
                // The saved city may be invalid, or libgweather may be unavailable.
            }
            return null;
        },
    };
}

function number(n, min, max) {
    if (!Number.isFinite(n) || n < min || n > max)
        throw new Error('Invalid weather value');
    return n;
}

function code(n, max = 99) {
    return number(Number.isInteger(n) ? n : NaN, 0, max);
}

function coordinates({name, latitude, longitude}) {
    if (!validCity(name))
        throw new Error('Invalid city');
    const lat = number(latitude, -90, 90).toFixed(2);
    const lon = number(longitude, -180, 180).toFixed(2);
    return `latitude=${lat}&longitude=${lon}`;
}

function forecastURL(place, rain) {
    // Keep one spare day for rolling the three-day view over at local midnight.
    return 'https://api.open-meteo.com/v1/forecast?' + coordinates(place) +
        `&current=${CURRENT}&daily=${DAILY}&hourly=${HOURLY}` +
        '&forecast_days=4&timezone=auto&timeformat=unixtime&temperature_unit=celsius&wind_speed_unit=kmh' +
        (rain ? '&minutely_15=rain,showers&forecast_minutely_15=6' : '');
}

function pack(name, at, {current: c, daily: d}, first = 0) {
    const fields = [name.trim(), at, number(c.temperature_2m, -120, 120),
        number(c.apparent_temperature, -120, 120), number(c.relative_humidity_2m, 0, 100),
        number(c.wind_speed_10m, 0, 500), code(c.weather_code), code(c.is_day, 1)];
    for (let i = first; i < first + 3; i++) {
        const low = number(d.temperature_2m_min[i], -120, 120);
        fields.push(code(d.weather_code[i]), low, number(d.temperature_2m_max[i], low, 120),
            number(d.precipitation_probability_max[i], 0, 100));
    }
    return fields.join('\t');
}

function probability(value) {
    return Number.isFinite(value) && value >= 0 && value <= 100 ? Math.round(value) : null;
}

function cacheForecast(name, at, forecast) {
    const {hourly, daily, timezone, utc_offset_seconds: offset} = forecast;
    const cache = {at, hourly, daily, payload: pack(name, at, forecast)};
    if (!Number.isInteger(offset) || offset < -12 * 3600 || offset > 14 * 3600)
        return cache;
    // The city's timezone, including DST, is independent of the desktop clock.
    let zone;
    if (typeof timezone === 'string' && timezone.length <= 80 && /^[a-zA-Z0-9_+-]+(\/[a-zA-Z0-9_+-]+)*$/.test(timezone))
        zone = GLib.TimeZone.new_identifier(timezone);
    zone ??= GLib.TimeZone.new_offset(offset);
    cache.local = epoch => GLib.DateTime.new_from_unix_utc(epoch).to_timezone(zone);
    const tomorrow = cache.local(at).add_days(1);
    cache.midnight = GLib.DateTime.new(zone, tomorrow.get_year(), tomorrow.get_month(),
        tomorrow.get_day_of_month(), 0, 0, 0)?.to_unix();
    // A response requested just before midnight may arrive on the following day.
    const boundary = daily.time?.[1];
    if (Number.isSafeInteger(boundary) && boundary <= at && at - boundary < 60)
        cache.midnight = boundary;
    if (daily.weather_code.length >= 4) {
        try {
            cache.tomorrow = pack(name, at, forecast, 1);
        } catch {
            // A missing fourth day must not invalidate today's three-day view.
        }
    }
    return cache;
}

function forecastFields({hourly, daily, local, aqi}, now) {
    const fields = ['-', '-', '-', aqi ?? '-'];
    if (!local)
        return fields;
    const current = local(now);
    fields[0] = current.get_utc_offset() / 1e6;
    const today = current.format('%F');
    for (const [i, key] of ['sunrise','sunset'].entries()) {
        if (!Array.isArray(daily[key]))
            continue;
        const time = daily[key].find(t => Number.isSafeInteger(t) && Math.abs(t - now) < 90000 &&
            local(t).format('%F') === today);
        if (time)
            fields[i + 1] = local(time).format('%H:%M');
    }
    if (!Array.isArray(hourly?.time))
        return fields;
    const start = hourly.time.findIndex(t => Number.isSafeInteger(t) && t > now);
    if (start < 0 || hourly.time[start] > now + 3600)
        return fields;
    const hours = [];
    for (let i = start; i < start + 24; i++) {
        const epoch = hourly.time[i], temp = hourly.temperature_2m?.[i];
        const sky = hourly.weather_code?.[i], day = hourly.is_day?.[i];
        if (epoch !== hourly.time[start] + (i - start) * 3600 ||
            !Number.isFinite(temp) || temp < -120 || temp > 120 ||
            !Number.isInteger(sky) || sky < 0 || sky > 99 || !(day === 0 || day === 1))
            return fields;
        hours.push(local(epoch).format('%H:%M'), Math.round(temp * 10) / 10, sky,
            probability(hourly.precipitation_probability?.[i]) ?? '-', day);
    }
    return fields.concat(hours);
}

// Open-Meteo labels precipitation by the *end* of the accumulation period.
// Match the next four quarter-hour rain amounts to their hourly probabilities.
function upcomingRain({hourly, minutely_15: minutes}, now) {
    if (!Array.isArray(hourly?.time))
        return 0;
    const samples = Array.isArray(minutes?.time) && minutes.time.length &&
        (Array.isArray(minutes.rain) || Array.isArray(minutes.showers)) ? minutes : hourly;
    let peak = 0;
    for (const [i, at] of samples.time.entries()) {
        if (!Number.isSafeInteger(at) || at <= now || at > now + 3600)
            continue;
        const wet = [samples.rain?.[i], samples.showers?.[i]].some(n => Number.isFinite(n) && n > 0 && n <= 500);
        if (!wet)
            continue;
        const hour = hourly.time.findIndex(t => Number.isSafeInteger(t) && t >= at && t < at + 3600);
        if (hour >= 0)
            peak = Math.max(peak, probability(hourly.precipitation_probability?.[hour]) ?? 0);
    }
    return peak;
}

export class Weather {
    constructor(send, {get = getJSON, saved = savedLocation, now = () => Math.floor(GLib.get_real_time() / 1e6),
        network = () => Gio.NetworkMonitor.get_default(), canAlert = () => false} = {}) {
        this.send = send;
        this.get = get;
        this.saved = saved;
        this.now = now;
        this.network = network;
        this.canAlert = canAlert;
        this.rainAlerts = new Map();
        this.enabled = false;
        this.paused = false;
    }

    configure(settings) {
        const enabled = !!settings.weatherEnabled && settings.weatherRank > 0;
        const city = cityQuery(settings.weatherCity ?? '');
        const language = resolveLanguage(settings.language);
        const choice = selectedCity(settings);
        const key = JSON.stringify(choice);
        const air = enabled && !!settings.weatherAir;
        this.rain = enabled && !!settings.weatherRain;
        this.threshold = Math.max(10, probability(settings.weatherRainThreshold) ?? 70);
        if (!this.rain) {
            this.rainAlerts.clear();
            if (this.cache)
                this.cache.rainKey = null;
        }
        if (this.enabled === enabled && (!enabled ||
            (city === this.city && key === this.choiceKey && (choice || language === this.language)))) {
            if (this.air !== air) {
                this._cancelAir();
                this.air = air;
                if (this.cache) {
                    this.cache.aqi = null;
                    if (!this.paused && !air)
                        this._sendForecast(true);
                    if (air && !this.paused && !this.pending && !this.cache.stale)
                        return this._loadAir();
                }
            }
            return;
        }
        this._reset();
        this.air = air;
        if (!enabled) {
            this.send('weather', 'off', '');
            return;
        }
        this.enabled = true;
        this.city = city;
        this.choiceKey = key;
        this.place = choice;
        this.language = language;
        if (choice && !choice.name) {
            this.send('weather', 'no-city', '');
            return;
        }
        this.monitor = this.network();
        this.connection = this.monitor.connect('notify::network-available', () => {
            if (!this.monitor.network_available || !this.failures || this.paused || this.pending)
                return;
            this._cancel();
            const elapsed = Math.max(0, this.now() - this.lastTry);
            this._schedule(Math.max(1, 30 - elapsed));
        });
        if (!city) {
            this.location = this.saved(() => {
                this._cancel();
                this.cache = null;
                return this._load();
            });
        }
        return this._load();
    }

    pause(paused) {
        if (paused === this.paused)
            return;
        this.paused = paused;
        if (!this.enabled)
            return;
        if (paused) {
            this._cancel();
            if (this.cache)
                this.cache.rainKey = null;
            this.send('weather', 'off', '');
        } else {
            return this._load();
        }
    }

    refresh() {
        const elapsed = this.now() - this.lastTry;
        if (this.lastTry && elapsed >= 0 && elapsed < 30)
            return;
        return this._load(true);
    }

    _cancelAir() {
        if (this.airDeadline)
            GLib.source_remove(this.airDeadline);
        this.airDeadline = 0;
        this.airPending?.cancel();
        this.airPending = null;
    }

    _cancel() {
        this._cancelAir();
        if (this.timer)
            GLib.source_remove(this.timer);
        if (this.deadline)
            GLib.source_remove(this.deadline);
        this.timer = this.deadline = 0;
        this.pending?.cancel();
        this.pending = null;
    }

    _sendForecast(clear = false, now = this.now()) {
        const fields = forecastFields(this.cache, now);
        if (clear || fields.length > 4 || fields.slice(1).some(value => value !== '-'))
            this.send('forecast', String(this.cache.at), fields.join('\t'));
    }

    _publish(clear = false) {
        const now = this.now();
        const cache = this.cache;
        const payload = now >= cache.midnight ? cache.tomorrow : cache.payload;
        if (!payload || now < cache.at || now - cache.at >= MAX_AGE) {
            this.send('weather', 'error', '');
            return;
        }
        this.send('weather', cache.stale ? 'stale' : 'ok', payload);
        this._sendForecast(clear, now);
    }

    async _loadAir() {
        const cache = this.cache;
        const request = new Gio.Cancellable();
        this.airPending = request;
        this.airDeadline = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 12, () => {
            this.airDeadline = 0;
            request.cancel();
            return GLib.SOURCE_REMOVE;
        });
        try {
            const url = 'https://air-quality-api.open-meteo.com/v1/air-quality?' + coordinates(this.place) +
                '&current=us_aqi&forecast_days=1';
            const response = await this.get(url, request);
            request.set_error_if_cancelled();
            if (this.airPending !== request || this.cache !== cache || !this.air || this.paused)
                return;
            cache.aqi = Math.round(number(response.current.us_aqi, 0, 500));
            this._sendForecast();
        } catch {
            // AQI is independent. A missing value must not discard the forecast.
        } finally {
            if (this.airPending === request)
                this._cancelAir();
        }
    }

    _alert(place, forecast, now) {
        if (!this.rain)
            return;
        const chance = upcomingRain(forecast, now);
        if (chance < this.threshold)
            return;
        for (const [key, at] of this.rainAlerts) {
            if (at > now || now - at >= 3600)
                this.rainAlerts.delete(key);
        }
        const key = coordinates(place);
        if (this.rainAlerts.has(key) || this.lastRainOffer === now)
            return;
        try {
            if (!this.canAlert())
                return;
        } catch {
            // Never interrupt the user if the desktop cannot confirm permission.
            return;
        }
        // Only one offer per stamp, even when switching cities within a second.
        this.lastRainOffer = now;
        this.cache.rainKey = key;
        this.send('rain', place.name.trim(), String(chance));
    }

    acknowledgeRain(stamp) {
        const cache = this.cache;
        if (!cache?.rainKey || cache.stale || stamp !== String(cache.at))
            return;
        this.rainAlerts.set(cache.rainKey, this.now());
        cache.rainKey = null;
    }

    _schedule(seconds) {
        // Reuse the polling timer to advance the cached view between requests.
        // Keep the original network deadline, including during offline backoff.
        const now = this.now();
        const due = now + seconds;
        const times = this.cache?.hourly?.time;
        const hour = Array.isArray(times) && times.find(t => Number.isSafeInteger(t) && t > now);
        const midnight = this.cache?.midnight;
        const wake = Math.min(due, hour || due, midnight > now ? midnight : due);
        this._arm(wake - now, () => {
            const remaining = due - this.now();
            if (wake < due && remaining > 0 && remaining <= seconds) {
                this._publish(true);
                this._schedule(remaining);
            } else {
                this._load(true);
            }
        });
    }

    _arm(seconds, run) {
        this.timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, seconds, () => {
            this.timer = 0;
            run();
            return GLib.SOURCE_REMOVE;
        });
    }

    async _load(force = false) {
        if (!this.enabled || this.paused || this.pending)
            return;
        if (this.place && !this.place.name) {
            this.send('weather', 'no-city', '');
            return;
        }
        this._cancel();
        const now = this.now();
        const age = now - this.cache?.at;
        if (age < 0 || age >= MAX_AGE)
            this.cache = null;
        if (!force && this.cache && age < INTERVAL && !this.cache.stale) {
            this._publish();
            this._schedule(INTERVAL - age);
            if (this.air && this.cache.aqi == null)
                this._loadAir();
            return;
        }
        const request = new Gio.Cancellable();
        this.pending = request;
        this.deadline = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, 25, () => {
            this.deadline = 0;
            request.cancel();
            return GLib.SOURCE_REMOVE;
        });
        this.lastTry = now;
        if (!this.cache)
            this.send('weather', 'loading', '');
        let failed = false, updated = false;
        try {
            let place = this.place;
            if (!this.city) {
                place = await this.location?.read();
            } else if (!place && validCity(this.city)) {
                const response = await this.get(searchURL(this.city, this.language, 1), request);
                place = response.results?.[0];
            }
            request.set_error_if_cancelled();
            if (!place) {
                this.send('weather', this.city ? 'not-found' : 'no-city', '');
                return;
            }
            const url = forecastURL(place, this.rain);
            this.place = place;
            const forecast = await this.get(url, request);
            request.set_error_if_cancelled();
            const at = this.now();
            this.cache = cacheForecast(place.name, at, forecast);
            updated = true;
            this._publish();
            this._alert(place, forecast, at);
        } catch {
            if (this.pending !== request)
                return;
            failed = true;
            const elapsed = this.now() - this.cache?.at;
            if (this.cache && elapsed >= 0 && elapsed < MAX_AGE) {
                this.cache.stale = true;
                this._publish();
            } else {
                this.cache = null;
                this.send('weather', 'error', '');
            }
        } finally {
            if (this.pending === request) {
                this.pending = null;
                this._cancel();
                this.failures = failed ? Math.min(this.failures + 1, RETRY.length) : 0;
                this._schedule(this.failures ? RETRY[this.failures - 1] : INTERVAL);
                if (updated && this.air)
                    this._loadAir();
            }
        }
    }

    _reset() {
        this._cancel();
        if (this.connection)
            this.monitor.disconnect(this.connection);
        this.connection = this.failures = 0;
        this.monitor = this.choiceKey = null;
        this.location?.destroy();
        this.location = this.cache = this.place = null;
        this.city = '';
        this.lastTry = 0;
        this.enabled = false;
    }

    destroy() {
        this._reset();
        this.rainAlerts.clear();
    }
}
