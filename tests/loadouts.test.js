const test = require('node:test')
const assert = require('node:assert/strict')
const fs = require('node:fs')
const vm = require('node:vm')
const path = require('node:path')

// Run the shipped setup function without a browser, Steam or a database.
async function setup (post, catalogs = {}, requests = [], imageCdn = '') {
  let ui, mounted
  const context = vm.createContext({
    URLSearchParams,
    document: { location: { search: '' }, getElementById: () => ({ dataset: { imageCdn } }) },
    Vue: {
      ref: value => ({ value }),
      computed: get => ({ get value () { return get() } }),
      watch: () => {},
      onMounted: callback => { mounted = callback },
      createApp: options => ({ use () {}, mount () { ui = options.setup() } })
    },
    Vuetify: { createVuetify: () => ({}), useDisplay: () => ({ mobile: false }) },
    axios: {
      defaults: {},
      post,
      async get (url) {
        if (url.endsWith('action=check')) return { data: { ...ui.session.value, steamid: 'test' } }
        const name = url.split('get-')[1].split('&')[0]
        requests.push(name)
        assert.match(url, /lang=zh-CN$/)
        return { data: catalogs[name] ?? [] }
      }
    }
  })
  for (const file of ['weapons.js', 'app.js']) {
    vm.runInContext(fs.readFileSync(path.join(__dirname, '..', 'js', file), 'utf8'), context)
  }
  await mounted()
  return ui
}

test('pin response updates the team that sent it, even after a tab switch', async () => {
  let sent
  const ui = await setup(async (url, body) => {
    sent = { url, ...body }
    return { data: { ok: true } }
  })
  const pending = ui.setPin('874')
  ui.tabPinsTeam.value = 'counter-terrorists'
  await pending
  assert.deepEqual(sent, { url: './api/?action=set-pin', team: 'terrorists', pin_id: '874' })
  assert.equal(ui.currentPin.value, -1)
  assert.equal(ui.session.value.selected_pin.t, '874')
})

test('empty or failed responses do not mark an item as saved', async () => {
  for (const post of [async () => ({ data: '' }), async () => { throw new Error('offline') }]) {
    const ui = await setup(post)
    await ui.setMusic(10)
    assert.equal(ui.currentMusic.value, -1)
    assert.equal(ui.saveError.value, true)
    assert.equal(ui.saving.value, false)
  }
})

test('fifth sticker wear, placement and charm survive missing catalog items', async () => {
  let sent
  const ui = await setup(async (_, body) => {
    sent = body
    return { data: { ok: true } }
  })
  const id = ui.weaponsFiltered.value[0].weapon_defindex
  ui.session.value.selected_skins.t[id] = {
    weapon_paint_id: 9999, weapon_wear: 0, weapon_stattrak: '1',
    weapon_sticker_4: '13;1;0.1;0.2;0.4;1;45', weapon_keychain: '25;1;2;3;42'
  }
  ui.openModalSkin(0)
  assert.equal(ui.modalSkin.value.open, true)
  assert.equal(ui.modalSkin.value.form.stickers.length, 5)
  await ui.openModalSticker(4)
  assert.equal(ui.modalSticker.value.form.wear, '0.4')
  ui.modalSticker.value.form.wear = '0.25'
  ui.setSticker()
  await ui.setSkin()
  assert.equal(sent.sticker4, '13;1;0.1;0.2;0.25;1;45')
  assert.equal(sent.keychain, '25;1;2;3;42')
  assert.equal(sent.wear, 0)
  assert.equal(sent.stattrack, 1)
  ui.openModalSkin(0)
  await ui.openModalSticker(4)
  assert.equal(ui.modalSticker.value.form.wear, '0.25')
})

test('a missing catalog does not prevent loading agent models', async () => {
  const ui = await setup(null, {
    skins: '<html>Unavailable</html>',
    agents: ['agents', 'characters'].map(prefix => ({
      name: 'Test', team: { id: 'terrorists' }, model_player: prefix + '/models/team/model.vmdl'
    }))
  })
  assert.match(ui.loadError.value, /皮肤/)
  ui.page.value = ['agents']
  await ui.loadPage('agents')
  assert.equal(ui.loadError.value, '')
  assert.equal(ui.agentsFiltered.value.length, 2)
  for (const item of ui.agentsFiltered.value) assert.equal(item.model_player, 'team/model')
})

test('Chinese and English weapon names and full-width characters find the same weapon', async () => {
  const ui = await setup()
  for (const term of ['沙漠之鹰', 'desert eagle', 'ＤｅｓｅｒｔＥａｇｌｅ']) {
    ui.weaponSearchInput.value = term
    assert.equal(ui.weaponsFiltered.value.length, 1)
    assert.equal(ui.weaponsFiltered.value[0].weapon_defindex, 1)
  }
  ui.weaponSearchInput.value = 'AK47'
  assert.equal(ui.weaponsFiltered.value[0].weapon_defindex, 7)
})

test('catalogs load on demand, share in-flight requests and retry after failure', async () => {
  const requests = []
  const catalogs = { stickers: '<html>offline</html>' }
  const ui = await setup(null, catalogs, requests)
  assert.deepEqual(requests, ['skins', 'keychains'])
  ui.openModalSkin(0)
  await ui.openModalSticker(0)
  assert.equal(ui.stickerError.value, true)
  catalogs.stickers = [{ name: '印花 | 射手', id: 'sticker-1', image: 'item.png' }]
  await Promise.all([ui.openModalSticker(1), ui.openModalSticker(2)])
  assert.equal(ui.stickerError.value, false)
  assert.equal(ui.stickers.value[0].name, '射手')
  await ui.openModalSticker(3)
  assert.deepEqual(requests, ['skins', 'keychains', 'stickers', 'stickers'])
})

test('only catalog thumbnail addresses use an optional HTTPS CDN', async () => {
  const key = 'a'.repeat(64)
  const path = './image.php?k=' + key
  const items = () => ({ skins: [path, './data/zh-CN/images/example.png'].map(image => ({
    image, paint_index: 1, category: { id: 'rifle' }
  })) })
  const ui = await setup(null, items(), [], 'https://cdn.example.com/skins/')
  assert.equal(ui.skins.value[0].image, 'https://cdn.example.com/skins/image.php?k=' + key)
  assert.equal(ui.skins.value[1].image, './data/zh-CN/images/example.png')
  assert.equal((await setup(null, items(), [], 'http://invalid.example')).skins.value[0].image, path)
  assert.equal((await setup(null, items())).skins.value[0].image, path)
})

test('a new player can open the default weapon and browse locally served paints', async () => {
  const image = './image.php?k=' + 'b'.repeat(64)
  const ui = await setup(null, { skins: [{
    name: 'AK-47 | AUTOEXEC', weapon: { id: 'weapon_ak47' },
    category: { id: 'rifle' }, paint_index: 1449, image
  }] })
  ui.weaponSearchInput.value = 'AK47'
  ui.openModalSkin(0)
  assert.equal(ui.modalSkin.value.open, true)
  assert.equal(ui.modalSkin.value.skin.name, '默认')
  assert.equal(ui.modalSkinSearchResultItems.value[1].image, image)
  assert.equal(ui.loadError.value, '')
})

test('the gallery keeps saved paint separate from featured previews and respects team filters', async () => {
  const rows = [707, 801, 1141].map(id => ({
    weapon: { id: 'weapon_ak47' }, paint_index: String(id), category: { id: 'rifle' },
    name: 'AK-47 | ' + id, rarity: {color: '#abc'}, image: './image.php?k=' + id
  }))
  const ui = await setup(null, {skins: rows})
  assert.equal(ui.weaponCards.value[0].skin.paint_index, '707')
  assert.equal(ui.weaponCards.value[0].equipped, false)
  ui.session.value.selected_skins.t[7] = {weapon_paint_id: 1141}
  assert.equal(ui.weaponCards.value[0].skin.paint_index, '1141')
  assert.equal(ui.weaponCards.value[0].equipped, true)
  ui.inspect(ui.highlight.value)
  assert.equal(ui.modalSkin.value.form.paint, '801')
  assert.equal(ui.session.value.selected_skins.t[7].weapon_paint_id, 1141)
  ui.toggleHeart(7)
  ui.showHearts.value = true
  assert.equal(ui.weaponCards.value.length, 1)
  ui.tabSkinsTeam.value = 'counter-terrorists'
  assert.equal(ui.weaponCards.value.length, 0)
  ui.clearFilters()
  assert.ok(ui.weaponCards.value.some(card => card.id === 60))
})

test('guest preview cannot submit a loadout', async () => {
  let sent = 0
  const ui = await setup(async () => { sent++ })
  ui.session.value.steamid = ''
  ui.openModalSkin(0)
  await ui.setSkin()
  assert.equal(sent, 0)
  assert.equal(ui.loginNeeded.value, true)
})
