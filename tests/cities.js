// Exercise the city chooser without a display or access to any weather service.
import Gio from 'gi://Gio';
import {mountCityChoices} from '../extension/cities.js';
import {searchCities, selectedCity} from '../extension/weather.js';
import {nextWeatherCity, weatherPlaces} from '../extension/config.js';

function check(ok, label) {
    if (!ok)
        throw new Error(label);
}

const places = [
    {name: 'Paris', admin1: 'Île-de-France', country: 'France', latitude: 48.8534, longitude: 2.3488},
    {name: 'Paris', admin1: 'Texas', country: 'United States', latitude: 33.662, longitude: -95.5555},
];
const seen = [];
const lookup = async (url, request) => {
    seen.push({url, request});
    return {results: [...places, places[0], {...places[0], name: 'City\tbad'}, {...places[0], latitude: 91}]};
};
const results = await searchCities('Paris，FR', 'zh-CN', new Gio.Cancellable(), lookup);
check(seen[0].url.endsWith('name=Paris%2CFR&count=8&language=zh'), 'encoded city and country');
check(results.length === 2 && results[0].latitude === 48.85 && results[1].longitude === -95.56,
    'ambiguous cities, duplicate removal and limited precision');
await searchCities('City\nextra', 'en', new Gio.Cancellable(), lookup);
check(seen.length === 1, 'invalid input is never sent');

class Row {
    events = new Map();
    children = [];
    add(row) {this.children.push(row);}
    append(row) {this.add(row);}
    index() {}
    connect(signal, handler) {this.events.set(signal, handler);}
    emit(signal) {return this.events.get(signal)?.();}
    set model(entries) {this.entries = entries; this.selected = 0;}
}
const group = new Row(), city = new Row(), online = new Row(), rank = new Row(), window = new Row();
const config = {language: 'en', weatherEnabled: false, weatherRank: 12, weatherCity: '', weatherLocation: ''};
city.text = '';
online.active = false;
let translate, rejectSave = false;
const searches = [], bindings = [], toasts = [];
const selector = mountCityChoices({
    group, city, online, rank, window, bindings,
    Adw: {ComboRow: Row}, Gtk: {Button: Row, Box: Row, Align: {}, StringList: {new: labels => labels}},
    t: key => config.language + key, localize(fn) { translate = fn; fn(); },
    toast: key => toasts.push(key), settings: () => config,
    save(changes) {
        if (rejectSave)
            throw new Error('read-only');
        Object.assign(config, changes);
    },
    search: (name, language, cancel) => new Promise((resolve, reject) => {
        searches.push({name, language, cancel, resolve, reject});
    }),
});
const [choices, button, saved, actions] = group.children;
function type(text) {
    city.text = text;
    city.emit('notify::text');
}
function enable(value) {
    config.weatherEnabled = online.active = value;
    online.emit('notify::active');
}
function select(index) {
    choices.selected = index;
    choices.emit('notify::selected');
}

type('Paris');
check(!searches.length && !button.sensitive, 'typing never searches');
await city.emit('apply');
check(!searches.length && !selectedCity(config).name, 'save a pending choice while offline');
enable(true);
check(!searches.length && !button.sensitive, 'wait for Shell privacy status before the first search');
selector.session({ready:false, reason:'starting'});
selector.session(null);
check(!searches.length, 'status loss cannot start a saved query');
selector.session({ready:true, reason:'ready'});
check(searches.length === 1 && searches[0].name === 'Paris' && !button.sensitive, 'enabling resolves saved query');
searches[0].resolve(results);
await Promise.resolve();
check(choices.visible && choices.sensitive && choices.entries[2].includes('Texas · United States') &&
    !selectedCity(config).name, 'show distinct regions without guessing the first result');
select(2);
check(selectedCity(config).admin1 === 'Texas' && !choices.sensitive && button.sensitive, 'persist explicit choice');
config.language = 'ko';
translate();
check(choices.title.startsWith('ko') && choices.entries[0].includes('Texas') && searches.length === 1,
    'translation preserves the selection without a new query');
type('P');
type('Paris');
check(searches.length === 1, 'editing while online stays local');
const first = city.emit('apply');
type('Riga');
check(searches[1].cancel.is_cancelled(), 'editing cancels an in-flight query');
const second = button.emit('clicked');
searches[2].resolve([]);
await second;
searches[1].resolve(results);
await first;
check(!choices.sensitive && choices.entries[0].includes('未找到城市') && selectedCity(config).admin1 === 'Texas',
    'empty results and old replies keep the committed choice');
const failed = button.emit('clicked');
searches.at(-1).reject(new Error('offline'));
await failed;
check(choices.entries[0].includes('请重试') && button.sensitive, 'an error can be retried');
const single = button.emit('clicked');
searches.at(-1).resolve([{name: 'Riga', country: 'Latvia', latitude: 56.95, longitude: 24.1}]);
await single;
check(selectedCity(config).name === 'Riga', 'a unique result can be applied directly');
check(saved.visible && saved.entries.length === 3 && saved.selected === 1 &&
    saved.entries[2].includes('Texas'), 'save confirmed cities with region labels');
const [remove, clear] = actions.children;
const count = searches.length;
saved.selected = 2;
saved.emit('notify::selected');
check(city.text === 'Paris' && selectedCity(config).admin1 === 'Texas' && searches.length === count,
    'switching to a saved match skips geocoding');
selector.external({...config,...nextWeatherCity(config)});
check(selectedCity(config).name === 'Riga' && saved.selected === 1 && city.text === 'Riga',
    'in-panel rotation updates preferences');
type('Test');
const hidden = city.emit('apply');
config.weatherRank = 0;
rank.emit('notify::value');
check(searches.at(-1).cancel.is_cancelled() && !button.sensitive, 'hiding the panel cancels city lookup');
searches.at(-1).resolve(results);
await hidden;
check(config.weatherCity === 'Riga', 'ignored reply while hidden');
config.weatherRank = 12;
rank.emit('notify::value');
type('x'.repeat(81));
await city.emit('apply');
check(city.text === 'Riga' && toasts.at(-1).includes('80'), 'invalid query restores prior input');
const cancelled = button.emit('clicked');
enable(false);
searches.at(-1).resolve(results);
await cancelled;
check(searches.at(-1).cancel.is_cancelled() && !choices.sensitive, 'switching off cancels pending lookup');
type('');
rejectSave = true;
await city.emit('apply');
check(city.text === 'Riga' && toasts.at(-1).includes('保存失败'), 'failed save restores city');
rejectSave = false;
type('');
await city.emit('apply');
check(!config.weatherLocation && !config.weatherCity, 'clearing the city restores GNOME Weather');
check(saved.selected === 0 && saved.visible && !remove.sensitive, 'GNOME fallback keeps saved choices');
enable(true);
config.sharePrivacy = true;
for (const state of [{ready:true, reason:'sharing'}, {ready:true, reason:'locked'}, null,
    {ready:false, reason:'starting'}]) {
    type('Paris');
    const interrupted = city.emit('apply');
    selector.session(state);
    check(searches.at(-1).cancel.is_cancelled() && !button.sensitive, 'pause lookup during ' + state?.reason);
    searches.at(-1).resolve(results);
    await interrupted;
    check(!config.weatherCity && !choices.sensitive, 'protected sessions ignore late results');
    selector.session({ready:true, reason: 'ready'});
}
config.sharePrivacy = false;
selector.session({ready:true, reason:'sharing'});
const sharingLookup = city.emit('apply');
config.sharePrivacy = true;
selector.session({ready:true, reason:'sharing'});
check(searches.at(-1).cancel.is_cancelled(), 'changing share privacy cancels an active lookup');
searches.at(-1).resolve(results);
await sharingLookup;
selector.session({ready:true, reason:'ready'});
for (let i = 0; i < 6; i++) {
    type('City ' + i);
    const task = city.emit('apply');
    searches.at(-1).resolve([{name: city.text, latitude: 31, longitude: 110 + i}]);
    await task;
}
check(saved.entries.length === 6 && !saved.entries.includes('City 0') && saved.entries.includes('City 5'),
    'keep only the five most recently confirmed cities');
type('City 4');
const duplicate = button.emit('clicked');
searches.at(-1).resolve([{name: 'City 4', latitude: 31, longitude: 114}]);
await duplicate;
check(weatherPlaces(config).places.filter(p => p.name === 'City 4').length === 1 &&
    saved.entries[1] === 'City 4', 're-confirming a city moves it to the front');
remove.emit('clicked');
check(!config.weatherCities.includes('City 4') && selectedCity(config).name === 'City 5',
    'removing the active city selects the next one');
clear.emit('clicked');
check(config.weatherCities, 'the first click asks for confirmation');
clear.emit('clicked');
check(!config.weatherCities && !config.weatherCity && !config.weatherLocation && !saved.visible && !actions.visible,
    'clear history and active location atomically');
type('City');
const closing = city.emit('apply');
window.emit('close-request');
check(searches.at(-1).cancel.is_cancelled(), 'window close cancels lookup');
searches.at(-1).resolve(results);
await closing;
check(!config.weatherCity, 'a late callback cannot write the configuration');
print('Weather city search, explicit selection, privacy, localization and cancellation passed');
