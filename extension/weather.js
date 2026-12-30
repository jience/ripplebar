// Open-Meteo is opt-in. Only explicit city choices are stored in preferences.
import Gio from 'gi://Gio';
import GLib from 'gi://GLib';
import {resolveLanguage} from './i18n.js';

const INTERVAL = 30 * 60;
const MAX_AGE = 6 * 60 * 60;
const RETRY = [60, 180, 600, INTERVAL];
const CURRENT = 'temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day';
const DAILY = 'weather_code,temperature_2m_min,temperature_2m_max,precipitation_probability_max';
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

function forecastURL({name, latitude, longitude}) {
    if (!validCity(name))
        throw new Error('Invalid city');
    const lat = number(latitude, -90, 90).toFixed(2);
    const lon = number(longitude, -180, 180).toFixed(2);
    return `https://api.open-meteo.com/v1/forecast?latitude=${lat}&longitude=${lon}` +
        `&current=${CURRENT}&daily=${DAILY}&forecast_days=3&timezone=auto&temperature_unit=celsius&wind_speed_unit=kmh`;
}

function pack(name, at, {current: c, daily: d}) {
    const fields = [name.trim(), at, number(c.temperature_2m, -120, 120),
        number(c.apparent_temperature, -120, 120), number(c.relative_humidity_2m, 0, 100),
        number(c.wind_speed_10m, 0, 500), code(c.weather_code), code(c.is_day, 1)];
    for (let i = 0; i < 3; i++) {
        const low = number(d.temperature_2m_min[i], -120, 120);
        fields.push(code(d.weather_code[i]), low, number(d.temperature_2m_max[i], low, 120),
            number(d.precipitation_probability_max[i], 0, 100));
    }
    return fields.join('\t');
}

export class Weather {
    constructor(send, {get = getJSON, saved = savedLocation, now = () => Math.floor(GLib.get_real_time() / 1e6),
        network = () => Gio.NetworkMonitor.get_default()} = {}) {
        this.send = send;
        this.get = get;
        this.saved = saved;
        this.now = now;
        this.network = network;
        this.enabled = false;
        this.paused = false;
    }

    configure(settings) {
        const enabled = !!settings.weatherEnabled && settings.weatherRank > 0;
        const city = cityQuery(settings.weatherCity ?? '');
        const language = resolveLanguage(settings.language);
        const choice = selectedCity(settings);
        const key = JSON.stringify(choice);
        if (this.enabled === enabled && (!enabled ||
            (city === this.city && key === this.choiceKey && (choice || language === this.language))))
            return;
        this.destroy();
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

    _cancel() {
        if (this.timer)
            GLib.source_remove(this.timer);
        if (this.deadline)
            GLib.source_remove(this.deadline);
        this.timer = this.deadline = 0;
        this.pending?.cancel();
        this.pending = null;
    }

    _schedule(seconds) {
        this.timer = GLib.timeout_add_seconds(GLib.PRIORITY_DEFAULT, seconds, () => {
            this.timer = 0;
            this._load(true);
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
            this.send('weather', 'ok', this.cache.payload);
            this._schedule(INTERVAL - age);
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
        let failed = false;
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
            const url = forecastURL(place);
            this.place = place;
            const forecast = await this.get(url, request);
            request.set_error_if_cancelled();
            const at = this.now();
            const payload = pack(place.name, at, forecast);
            this.cache = {at, payload};
            this.send('weather', 'ok', payload);
        } catch {
            if (this.pending !== request)
                return;
            failed = true;
            const elapsed = this.now() - this.cache?.at;
            if (this.cache && elapsed >= 0 && elapsed < MAX_AGE) {
                this.cache.stale = true;
                this.send('weather', 'stale', this.cache.payload);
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
            }
        }
    }

    destroy() {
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
}
