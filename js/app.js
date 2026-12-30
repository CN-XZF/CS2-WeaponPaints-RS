axios.defaults.withCredentials = true
axios.defaults.timeout = 15000

const { createApp, ref, onMounted, computed, watch } = Vue
const { createVuetify, useDisplay } = Vuetify

const vuetify = createVuetify({
  theme: {
    defaultTheme: 'light',
    themes: { light: { colors: {primary: '#0071e3'} }, dark: { colors: {primary: '#55aaff'} } }
  }
})

const app = createApp({
  setup () {
    const lang = ref('zh-CN')

    const loaded = ref(false)
    const { mobile } = useDisplay()

    // Tab
    const page = ref(['skins'])
    const tabAgentsTeam = ref('terrorists')
    const tabGlovesTeam = ref('terrorists')
    const tabKnifeTeam = ref('terrorists')
    const tabMusicTeam = ref('terrorists')
    const tabPinsTeam = ref('terrorists')
    const tabSkinsTeam = ref('terrorists')

    const teamKey = team => team === 'terrorists' ? 't' : 'ct'
    const currentKnife = computed(() => session.value.selected_knife[teamKey(tabKnifeTeam.value)])
    const currentGlove = computed(() => session.value.selected_glove[teamKey(tabGlovesTeam.value)])
    const currentMusic = computed(() => session.value.selected_music[teamKey(tabMusicTeam.value)])
    const currentPin = computed(() => session.value.selected_pin[teamKey(tabPinsTeam.value)])
    const loadError = ref('')
    const profileError = ref(false)
    const stickerError = ref(false)
    const pendingCount = ref(0)
    const catalogBusy = computed(() => pendingCount.value > 0)
    const saveError = ref(false)
    const saving = ref(false)

    // Weapon Modal
    const modalSkin = ref({
      open: false,
      weapon_defindex: '',
      weapon_name: '',
      isKnife: false,
      skin: {
        name: '',
        image: '',
        color: ''
      },
      search: {
        page: 1,
        pages: 1,
        input: '',
        itemsPerPage: 24,
        results: []
      },
      form: {
        paint: 0,
        wear: 0.001,
        seed: 0,
        name: '',
        stattrack: 0,
        stickers: [],
        keychain: {
          id: 0,
          seed: 0,
          image: ''
        }
      }
    })

    const validateWear = (type) => {
      if (type == 'skin') {
        const value = parseFloat(modalSkin.value.form.wear)
        if (isNaN(value) || value < 0 || value > 1 || modalSkin.value.form.paint == '0') modalSkin.value.form.wear = 0.001
      } else if (type == 'sticker') {
        const value = parseFloat(modalSticker.value.form.wear)
        if (isNaN(value) || value < 0 || value > 1) modalSticker.value.form.wear = 0.001
      }
    }
    const validateSeed = (type) => {
      if (type == 'skin') {
        const value = parseFloat(modalSkin.value.form.seed)
        if (isNaN(value) || value > 1000 || value < 0 || modalSkin.value.form.paint == '0') modalSkin.value.form.seed = 0
        else modalSkin.value.form.seed = Math.round(value)
      } else if (type == 'keychain') {
        const value = parseFloat(modalKeychain.value.form.seed)
        if (isNaN(value) || value > 1000 || value < 0) modalKeychain.value.form.seed = 0
        else modalKeychain.value.form.seed = Math.round(value)
      }
    }
    const openModalSkin = (i) => {
      try {
        const weapon = typeof i === 'number' ? weaponsFiltered.value[i] : i
        const modal = modalSkin.value
        modal.weapon_defindex = weapon.weapon_defindex
        modal.weapon_name = weapon.name
        modal.isKnife = knives.includes(weapon)
        modal.team = tabSkinsTeam.value
        const skinData = session.value.selected_skins[teamKey(modal.team)]?.[weapon.weapon_defindex]
        const form = modal.form
        form.paint = Number(skinData?.weapon_paint_id ?? 0)
        form.wear = skinData?.weapon_wear ?? 0.001
        form.seed = skinData?.weapon_seed ?? 0
        form.stattrack = Number(skinData?.weapon_stattrak ?? 0)
        form.name = skinData?.weapon_nametag ?? ''

        // Keep the plugin's placement, scale and rotation when editing wear.
        form.stickers = Array.from({ length: 5 }, (_, slot) => {
          const parts = (skinData?.[`weapon_sticker_${slot}`] || '0;0;0;0;0;0;0').split(';')
          const id = parts[0]
          const image = id === '0' ? '' : stickerById.get(String(id))?.image ?? ''
          return { parts, id, wear: parts[4] ?? 0, image }
        })
        const parts = (skinData?.weapon_keychain || '0;0;0;0;0').split(';')
        const id = parts[0]
        const image = id === '0' ? '' : keychains.value.find(item => item.id == id)?.image ?? ''
        form.keychain = { parts, id, seed: parts[4] ?? 0, image }

        modalSkin.value.search.page = 1
        modalSkin.value.search.pages = 1
        modal.search.input = weapon.name
        if (form.stickers.some(item => item.id != 0)) {
          ensureCatalog('stickers').then(() => {
            for (const item of form.stickers) item.image = stickerById.get(String(item.id))?.image || ''
          }).catch(() => { stickerError.value = true })
        }

        const result = form.paint && (skins.value.find(skin =>
          skin.paint_index == form.paint && skin.weapon.id === weapon.weapon_name
        ) || skins.value.find(skin => skin.paint_index == form.paint))
        modal.skin = {
          image: result?.image || weapon.image,
          name: result?.name || (form.paint ? `涂装 #${form.paint}` : '默认'),
          color: result?.rarity?.color || '#000'
        }

        modalSkin.value.open = true

        onModalSkinSearch()
      } catch (error) {
        loadError.value = '打开武器失败，请刷新后重试。'
      }
    }
    const closeModalSkin = () => {
      modalSkin.value.open = false
    }
    const onModalSkinSearch = () => {
      modalSkin.value.search.page = 1
      const weapon = weapons.find(weapon => weapon.weapon_defindex == modalSkin.value.weapon_defindex)
      const query = modalSkin.value.search.input
      modalSkin.value.search.results = query === weapon.name
        ? skins.value.filter(skin => skin.weapon.id === weapon.weapon_name)
        : filterItems(skins.value, query)
      modalSkin.value.search.results.unshift({
        id: '-1',
        name: '默认',
        weapon: {
          id: weapon.weapon_name,
          name: weapon.name
        },
        rarity: {
          color: '#000'
        },
        paint_index: '0',
        image: weapon.image
      })
      modalSkin.value.search.pages = Math.ceil(modalSkin.value.search.results.length / modalSkin.value.search.itemsPerPage);
    }
    const modalSkinSearchResultItems = computed(() => {
      const start = (modalSkin.value.search.page - 1) * modalSkin.value.search.itemsPerPage
      const end = start + modalSkin.value.search.itemsPerPage
      return modalSkin.value.search.results.slice(start, end)
    })
    const onModalSkinSelect = (skin) => {
      modalSkin.value.form.paint = skin.paint_index
      modalSkin.value.skin.image = skin.image
      modalSkin.value.skin.name = skin.name
      modalSkin.value.skin.color = skin.rarity.color
    }

    // Sticker
    const modalSticker = ref({
      open: false,
      slot: 0,
      search: {
        page: 1,
        pages: 1,
        input: '',
        itemsPerPage: 24,
        results: []
      },
      form: {
        wear: 0.001,
        id: 0
      },
      sticker: {
        image: '',
        name: '',
        color: '#000'
      }
    })
    const openModalSticker = async (slot) => {
      modalSticker.value.slot = slot
      modalSticker.value.search.page = 1
      modalSticker.value.search.pages = 1
      modalSticker.value.search.input = ''
      modalSticker.value.search.results = []
      modalSticker.value.open = true
      const sticker = modalSkin.value.form.stickers[slot]
      modalSticker.value.form.id = sticker.id
      modalSticker.value.form.wear = sticker.wear
      stickerError.value = false
      modalSticker.value.sticker = { image: './assets/empty.svg', name: '加载中…', color: '#000' }
      try {
        await ensureCatalog('stickers')
      } catch (error) {
        stickerError.value = true
      }
      if (!modalSticker.value.open || modalSticker.value.slot !== slot) return
      const result = stickerById.get(String(sticker.id))
      if (result) {
        modalSticker.value.sticker.image = result.image
        modalSticker.value.sticker.name = result.name
        modalSticker.value.sticker.color = result.rarity.color
      } else {
        modalSticker.value.sticker.image = './assets/empty.svg'
        modalSticker.value.sticker.name = sticker.id == 0 ? '无贴纸' : `贴纸 #${sticker.id}`
        modalSticker.value.sticker.color = '#000'
      }

      onModalStickerSearch()
    }
    const closeModalSticker = () => {
      modalSticker.value.open = false
    }
    const onModalStickerSearch = () => {
      modalSticker.value.search.page = 1
      modalSticker.value.search.results = filterItems(stickers.value, modalSticker.value.search.input)
      modalSticker.value.search.results.unshift({
        id: '0',
        name: '无贴纸',
        image: './assets/empty.svg',
        rarity: {
          color: '#000'
        }
      })
      modalSticker.value.search.pages = Math.ceil(modalSticker.value.search.results.length / modalSticker.value.search.itemsPerPage);
    }
    const modalStickerSearchResultItems = computed(() => {
      const start = (modalSticker.value.search.page - 1) * modalSticker.value.search.itemsPerPage
      const end = start + modalSticker.value.search.itemsPerPage
      return modalSticker.value.search.results.slice(start, end)
    })
    const onModalStickerSelect = (sticker) => {
      modalSticker.value.form.id = sticker.id
      modalSticker.value.sticker.image = sticker.image
      modalSticker.value.sticker.name = sticker.name
      modalSticker.value.sticker.color = sticker.rarity.color
    }

    // Keychain
    const modalKeychain = ref({
      open: false,
      slot: 0,
      search: {
        page: 1,
        pages: 1,
        input: '',
        itemsPerPage: 24,
        results: []
      },
      form: {
        seed: 0,
        id: 0
      },
      keychain: {
        image: '',
        name: '',
        color: '#000'
      }
    })
    const openModalKeychain = () => {
      modalKeychain.value.search.page = 1
      modalKeychain.value.search.pages = 1
      modalKeychain.value.search.input = ''
      modalKeychain.value.search.results = []
      modalKeychain.value.open = true
      modalKeychain.value.form.id = modalSkin.value.form.keychain.id
      modalKeychain.value.form.seed = modalSkin.value.form.keychain.seed
      const result = keychains.value.find(item => item.id == modalKeychain.value.form.id)
      if (result) {
        modalKeychain.value.keychain.image = result.image
        modalKeychain.value.keychain.name = result.name
        modalKeychain.value.keychain.color = result.rarity.color
      } else {
        modalKeychain.value.keychain.image = './assets/empty.svg'
        modalKeychain.value.keychain.name = modalKeychain.value.form.id == 0 ? '无挂件' : `挂件 #${modalKeychain.value.form.id}`
        modalKeychain.value.keychain.color = '#000'
      }

      onModalKeychainSearch()
    }
    const closeModalKeychain = () => {
      modalKeychain.value.open = false
    }
    const onModalKeychainSearch = () => {
      modalKeychain.value.search.page = 1
      modalKeychain.value.search.results = filterItems(keychains.value, modalKeychain.value.search.input)
      modalKeychain.value.search.results.unshift({
        id: '0',
        name: '无挂件',
        image: './assets/empty.svg',
        rarity: {
          color: '#000'
        }
      })
      modalKeychain.value.search.pages = Math.ceil(modalKeychain.value.search.results.length / modalKeychain.value.search.itemsPerPage);
    }
    const modalKeychainSearchResultItems = computed(() => {
      const start = (modalKeychain.value.search.page - 1) * modalKeychain.value.search.itemsPerPage
      const end = start + modalKeychain.value.search.itemsPerPage
      return modalKeychain.value.search.results.slice(start, end)
    })
    const onModalKeychainSelect = (keychain) => {
      modalKeychain.value.form.id = keychain.id
      modalKeychain.value.keychain.image = keychain.image
      modalKeychain.value.keychain.name = keychain.name
      modalKeychain.value.keychain.color = keychain.rarity.color
    }

    // Session
    const session = ref({
      steamid: '',
      steam_avatar: '',
      steam_personaname: '',
      selected_skins: {
        t: {},
        ct: {}
      },
      selected_knife: {
        t: 'weapon_knife_t',
        ct: 'weapon_knife'
      },
      selected_glove: {
        t: -1,
        ct: -1
      },
      selected_music: {
        t: -1,
        ct: -1
      },
      selected_pin: {
        t: -1,
        ct: -1
      },
      selected_agents: {
        t: '',
        ct: ''
      }
    })

    // Item Data
    const knives = KNIVES
    const weapons = WEAPONS.concat(KNIVES)
    const defIndexes = DEFINDEXES
    const skins = ref([])
    const gloves = ref([])
    const musics = ref([])
    const agents = ref([])
    const stickers = ref([])
    const stickerById = new Map()
    const keychains = ref([])
    const pins = ref([])
    const knifeSearchInput = ref('')
    const weaponSearchInput = ref('')
    const glovesSearchInput = ref('')
    const musicsSearchInput = ref('')
    const pinsSearchInput = ref('')
    const agentsSearchInput = ref('')
    // T阵营专属武器
    const T_ONLY_WEAPONS = ['weapon_ak47', 'weapon_galilar', 'weapon_tec9', 'weapon_mac10', 'weapon_sg556', 'weapon_g3sg1']
    // CT阵营专属武器
    const CT_ONLY_WEAPONS = ['weapon_m4a1', 'weapon_m4a1_silencer', 'weapon_famas', 'weapon_usp_silencer', 'weapon_fiveseven', 'weapon_mp9', 'weapon_aug', 'weapon_scar20']

    const normalize = value => String(value ?? '').normalize('NFKC').toLowerCase().replace(/[\s-]/g, '')
    const matches = (weapon, query) => normalize(weapon.name).includes(query) || normalize(weapon.alias).includes(query)
    const weaponsFiltered = computed(() => {
      const query = normalize(weaponSearchInput.value)
      const excluded = tabSkinsTeam.value === 'terrorists' ? CT_ONLY_WEAPONS : T_ONLY_WEAPONS
      return weapons.filter(weapon => !excluded.includes(weapon.weapon_name) && matches(weapon, query))
    })
    const knivesFiltered = computed(() => knives.filter(knife => matches(knife, normalize(knifeSearchInput.value))))
    const filterItems = (items, input) => {
      const query = normalize(input)
      return items.filter(item => !query || normalize(item.name).includes(query))
    }
    const glovesFiltered = computed(() => filterItems(gloves.value, glovesSearchInput.value))
    const musicsFiltered = computed(() => filterItems(musics.value, musicsSearchInput.value))
    const pinsFiltered = computed(() => filterItems(pins.value, pinsSearchInput.value))
    const agentsFiltered = computed(() => filterItems(agents.value, agentsSearchInput.value)
      .filter(agent => agent.team.id === tabAgentsTeam.value))

    // Item Actions
    const saveItem = async (action, team, payload, apply) => {
      if (!session.value.steamid) { loginNeeded.value = true; return }
      if (saving.value) return
      saving.value = true
      saveError.value = false
      try {
        const { data } = await axios.post(`./api/?action=set-${action}`, { ...payload, team })
        if (data?.ok !== true) throw new Error('Save not confirmed')
        apply(teamKey(team))
        toast.value = true
      } catch (error) {
        saveError.value = true
      } finally {
        saving.value = false
      }
    }
    const setMusic = id => saveItem('music', tabMusicTeam.value, { music_id: id }, key => {
      session.value.selected_music[key] = id
    })
    const setPin = id => saveItem('pin', tabPinsTeam.value, { pin_id: id }, key => {
      session.value.selected_pin[key] = id
    })
    const setKnife = knife => saveItem('knife', tabKnifeTeam.value, { knife }, key => {
      session.value.selected_knife[key] = knife
    })
    const setAgent = model => saveItem('agent', tabAgentsTeam.value, { model }, key => {
      session.value.selected_agents[key] = model === 'null' ? '' : model
    })
    const setGlove = (defIndex, paint) => saveItem('glove', tabGlovesTeam.value, { defIndex, paint }, key => {
      session.value.selected_glove[key] = paint
    })

    const serializeItem = (item, value) => {
      const parts = [...item.parts]
      if (item.id == 0) return parts.fill(0).join(';')
      parts[0] = item.id
      parts[4] = value
      return parts.join(';')
    }
    const setSkin = () => {
      const { form, team, weapon_defindex: defIndex } = modalSkin.value
      const payload = {
        defIndex,
        paint: form.paint,
        wear: form.wear,
        seed: form.seed,
        nametag: form.name,
        stattrack: form.stattrack,
        keychain: serializeItem(form.keychain, form.keychain.seed)
      }
      const saved = {
        weapon_paint_id: payload.paint,
        weapon_seed: payload.seed,
        weapon_wear: payload.wear,
        weapon_nametag: payload.nametag,
        weapon_stattrak: payload.stattrack,
        weapon_keychain: payload.keychain
      }
      form.stickers.forEach((sticker, slot) => {
        const encoded = serializeItem(sticker, sticker.wear)
        payload[`sticker${slot}`] = encoded
        saved[`weapon_sticker_${slot}`] = encoded
      })
      return saveItem('skin', team, payload, key => {
        session.value.selected_skins[key][defIndex] = saved
        closeModalSkin()
      })
    }
    const setSticker = () => {
      const { slot, form, sticker } = modalSticker.value
      const target = modalSkin.value.form.stickers[slot]
      target.id = form.id
      target.wear = form.id == 0 ? 0 : form.wear
      target.image = form.id == 0 ? '' : sticker.image
      closeModalSticker()
    }
    const setKeychain = () => {
      const { form, keychain } = modalKeychain.value
      const target = modalSkin.value.form.keychain
      target.id = form.id
      target.seed = form.id == 0 ? 0 : form.seed
      target.image = form.id == 0 ? '' : keychain.image
      closeModalKeychain()
    }

    // Only UI preferences and public weapon model IDs are stored in this browser.
    const preference = (key, fallback) => {
      try { return JSON.parse(localStorage.getItem('wp.' + key)) ?? fallback } catch { return fallback }
    }
    const remember = (key, value) => {
      try { localStorage.setItem('wp.' + key, JSON.stringify(value)) } catch {}
    }
    const dark = ref(preference('dark', false) === true)
    watch(dark, value => remember('dark', value))
    const tabs = [
      ['skins', '皮肤', '武器皮肤', 'mdi-palette-outline', tabSkinsTeam, weaponSearchInput],
      ['knifes', '刀具', '刀具', 'mdi-knife-military', tabKnifeTeam, knifeSearchInput],
      ['gloves', '手套', '手套', 'mdi-boxing-glove', tabGlovesTeam, glovesSearchInput],
      ['agents', '探员', '探员', 'mdi-account-outline', tabAgentsTeam, agentsSearchInput],
      ['musics', '音乐盒', '音乐盒', 'mdi-music', tabMusicTeam, musicsSearchInput],
      ['pins', '徽章', '徽章', 'mdi-shield-star-outline', tabPinsTeam, pinsSearchInput]
    ].map(([id, label, title, icon, team, search]) => ({id, label, title, icon, team, search}))
    const active = computed(() => tabs.find(t => t.id === page.value[0]) || tabs[0])
    const setTab = id => {
      if (page.value[0] === id) return
      page.value[0] = id
      window.scrollTo(0, 0)
    }
    const group = ref('全部')
    const groups = {
      步枪: [7,8,10,13,16,39,60], 狙击枪: [9,11,38,40],
      手枪: [1,2,3,4,30,32,36,61,63,64], 冲锋枪: [17,19,23,24,26,33,34],
      重型武器: [14,25,27,28,29,35], 刀具: knives.map(w => w.weapon_defindex), 其他: [31]
    }
    const showHearts = ref(false)
    const savedHearts = preference('favorites', [])
    const hearts = ref(Array.isArray(savedHearts) ? savedHearts : [])
    const toggleHeart = id => {
      hearts.value = hearts.value.includes(id) ? hearts.value.filter(n => n !== id) : [...hearts.value, id]
      remember('favorites', hearts.value)
    }
    const clearFilters = () => {
      active.value.search.value = ''
      group.value = '全部'
      showHearts.value = false
    }
    // Tie every display image to an actual catalog paint. Saved choices take precedence.
    const samples = {
      deagle: 711, elite: 453, fiveseven: 1002, glock: 38, ak47: 707,
      aug: 913, awp: 344, famas: 1066, g3sg1: 739, galilar: 398,
      m249: 1148, m4a1: 309, mac10: 1025, p90: 1020, mp5sd: 781,
      ump45: 879, xm1014: 1021, bizon: 1418, mag7: 822, negev: 483,
      sawedoff: 673, tec9: 599, taser: 1172, hkp2000: 1055, mp7: 752,
      mp9: 1094, nova: 634, p250: 813, scar20: 196, sg556: 765,
      ssg08: 361, m4a1_silencer: 1017, usp_silencer: 922, cz75a: 622, revolver: 522,
      bayonet: 38, knife_css: 59, knife_flip: 418, knife_gut: 419, knife_karambit: 420,
      knife_m9_bayonet: 421, knife_tactical: 38, knife_falchion: 417, knife_survival_bowie: 418, knife_butterfly: 618,
      knife_push: 420, knife_cord: 421, knife_canis: 38, knife_ursus: 417, knife_gypsy_jackknife: 418,
      knife_outdoor: 419, knife_stiletto: 420, knife_widowmaker: 855, knife_skeleton: 38, knife_kukri: 59
    }
    const byWeapon = computed(() => {
      const lookup = new Map()
      for (const skin of skins.value) {
        const key = skin.weapon.id + '/' + skin.paint_index
        if (!lookup.has(key)) lookup.set(key, skin)
      }
      return lookup
    })
    const sample = (w, paint) => {
      const item = byWeapon.value.get(w.weapon_name + '/' + paint)
      return item && { ...item, image: './assets/showcase/' + w.weapon_name.slice(7) + '-' + paint + '.png' }
    }
    const featured = computed(() => {
      const first = teamKey(tabSkinsTeam.value) === 't' ? [7,801] : [60,1177]
      return [first, [9,344], [1,711]].flatMap(([def,paint], index) => {
        const weapon = weapons.find(w => w.weapon_defindex === def)
        const skin = sample(weapon, paint)
        return skin ? [{weapon,skin,index}] : []
      })
    })
    const slide = ref(0)
    const highlight = computed(() => featured.value[slide.value] || featured.value[0])
    const step = amount => {
      const count = featured.value.length
      if (count) slide.value = (slide.value + amount + count) % count
    }
    let startPoint
    const startSwipe = event => { startPoint = event.touches.length === 1 ? event.touches[0] : null }
    const finishSwipe = event => {
      if (!startPoint || event.touches.length) return
      const dx = event.changedTouches[0].clientX - startPoint.clientX
      const dy = event.changedTouches[0].clientY - startPoint.clientY
      if (Math.abs(dx) > Math.max(46, Math.abs(dy) * 2)) step(dx > 0 ? -1 : 1)
      startPoint = null
    }
    const order = [7,60,9,1,4,61,16,13,17,19,40,30,39,11,8,10,38]
    const weaponCards = computed(() => {
      const saved = session.value.selected_skins?.[teamKey(tabSkinsTeam.value)] || {}
      return weaponsFiltered.value
        .filter(w => !showHearts.value || hearts.value.includes(w.weapon_defindex))
        .filter(w => !groups[group.value] || groups[group.value].includes(w.weapon_defindex))
        .map(weapon => {
          const id = weapon.weapon_defindex
          const paint = saved[id]?.weapon_paint_id
          const chosen = paint == null ? samples[weapon.weapon_name.slice(7)] : Number(paint)
          const skin = chosen === samples[weapon.weapon_name.slice(7)] ? sample(weapon, chosen)
            : byWeapon.value.get(weapon.weapon_name + '/' + chosen) || skins.value.find(s => s.paint_index == chosen)
          return {id, weapon, skin, equipped: Number(paint) > 0, rank: order.includes(id) ? order.indexOf(id) : 99,
            detail: skin ? shortName(skin.name) : Number(paint) ? '涂装 #' + paint : '默认'}
        }).sort((a,b) => a.rank - b.rank)
    })
    const shortName = name => name.split('|').pop().trim()
    const inspect = ({weapon,skin}) => {
      openModalSkin(weapon)
      if (modalSkin.value.open && skin) onModalSkinSelect(skin)
    }
    const otherItems = computed(() => {
      const t = teamKey(active.value.team.value)
      const items = []
      const add = (id, row, selected, choose) => items.push({
        id, name: row?.name || '恢复默认', image: row?.image, selected: !!session.value.steamid && selected, choose
      })
      switch (active.value.id) {
        case 'knifes':
          add('reset', null, ['weapon_knife_t','weapon_knife'].includes(currentKnife.value),
            () => setKnife(t === 't' ? 'weapon_knife_t' : 'weapon_knife'))
          for (const k of knivesFiltered.value) add(k.weapon_name,k,currentKnife.value === k.weapon_name,() => setKnife(k.weapon_name))
          break
        case 'gloves':
          add('reset', null, currentGlove.value == -1, () => setGlove(-1,-1))
          for (const g of glovesFiltered.value) add(g.id,g,currentGlove.value == g.paint_index,() => setGlove(defIndexes[g.weapon.id],g.paint_index))
          break
        case 'agents': {
          const selected = session.value.selected_agents?.[t]
          add('reset', null, !selected, () => setAgent('null'))
          for (const a of agentsFiltered.value) add(a.id,a,selected === a.model_player,() => setAgent(a.model_player))
          break
        }
        case 'musics':
        case 'pins': {
          const music = active.value.id === 'musics'
          const current = music ? currentMusic.value : currentPin.value
          const equip = music ? setMusic : setPin
          add('reset', null, current == -1, () => equip('-1'))
          for (const r of music ? musicsFiltered.value : pinsFiltered.value) add(r.id,r,current == r.id,() => equip(r.id))
        }
      }
      return active.value.search.value ? items.slice(1) : items
    })
    const dialogs = [
      { kind: 'skin', modal: modalSkin.value, results: modalSkinSearchResultItems, search: onModalSkinSearch,
        select: onModalSkinSelect, close: closeModalSkin, save: setSkin },
      { kind: 'sticker', modal: modalSticker.value, results: modalStickerSearchResultItems, search: onModalStickerSearch,
        select: onModalStickerSelect, close: closeModalSticker, save: setSticker },
      { kind: 'keychain', modal: modalKeychain.value, results: modalKeychainSearchResultItems, search: onModalKeychainSearch,
        select: onModalKeychainSelect, close: closeModalKeychain, save: setKeychain }
    ]
    const isChosen = (dialog, item) => dialog.kind === 'skin'
      ? Number(item.paint_index) === Number(dialog.modal.form.paint) && item.name === dialog.modal.skin.name
      : item.id == dialog.modal.form.id
    const moreInfo = ref(null)
    const toast = ref(false)
    const loginNeeded = ref(false)

    // Each catalog is loaded once per visit. Drop failed requests so they can be retried.
    const imageCdn = (document.getElementById?.('app')?.dataset.imageCdn || '').replace(/\/+$/, '')
    const requests = new Map()
    const installCatalog = {
      skins (data) {
        const paints = data.filter(item => item.paint_index != null)
        const isGlove = item => item.category.id === 'sfui_invpanel_filter_gloves'
        skins.value = Object.freeze(paints.filter(item => !isGlove(item)))
        gloves.value = paints.filter(item => isGlove(item) && item.paint_index != 0)
      },
      musics (data) {
        musics.value = data.filter(item => !item.id.endsWith('_st')).map(item => ({
          ...item, id: item.id.replace('music_kit-', '')
        }))
      },
      agents (data) {
        agents.value = data.filter(item => item.model_player && item.model_player !== 'null').map(item => ({
          ...item,
          model_player: item.model_player.replace(/^(agents|characters)\/models\//, '').replace(/\.vmdl$/, '')
        }))
      },
      stickers (data) {
        const items = data.map(item => ({
          ...item, name: item.name.replace(/^印花 *\| */, ''), id: item.id.replace('sticker-', '')
        }))
        for (const item of items) stickerById.set(item.id, item)
        stickers.value = Object.freeze(items)
      },
      keychains (data) {
        keychains.value = data.map(item => ({
          ...item, name: item.name.replace(/^挂件 *\| */, ''), id: item.id.replace('keychain-', '')
        }))
      },
      pins (data) {
        pins.value = data.filter(item => !item.type?.endsWith('Pass')).map(item => ({
          ...item, id: item.id.replace('collectible-', '')
        }))
      }
    }
    const ensureCatalog = name => {
      if (!requests.has(name)) {
        pendingCount.value++
        const request = axios.get(`./api/?action=get-${name}&lang=${lang.value}`).then(({ data }) => {
          if (!Array.isArray(data)) throw new Error('Invalid catalog')
          // Only public thumbnail requests may go to the configured CDN.
          if (/^https:\/\/[a-z0-9.-]+(?:\/[a-z0-9_/-]+)?$/i.test(imageCdn)) {
            for (const item of data) {
              if (/^\.\/image\.php\?k=[0-9a-f]{64}$/.test(item.image)) {
                item.image = imageCdn + item.image.slice(1)
              }
            }
          }
          installCatalog[name](data)
        }).catch(error => {
          requests.delete(name)
          throw error
        }).finally(() => { pendingCount.value-- })
        requests.set(name, request)
      }
      return requests.get(name)
    }
    const pageCatalogs = {
      skins: ['skins', 'keychains'], gloves: ['skins'], knifes: [],
      agents: ['agents'], musics: ['musics'], pins: ['pins']
    }
    const loadPage = async name => {
      const catalogs = pageCatalogs[name]
      if (!catalogs) return
      loadError.value = ''
      const results = await Promise.allSettled(catalogs.map(ensureCatalog))
      if (name !== page.value[0]) return
      const names = { skins: '皮肤和手套', keychains: '挂件', agents: '探员', musics: '音乐盒', pins: '徽章' }
      const missing = catalogs.filter((_, i) => results[i].status === 'rejected')
      if (missing.length) loadError.value = missing.map(key => names[key]).join('、') + '目录加载失败，请重试。'
    }

    const checkUser = async () => {
      try {
        const { data } = await axios.get('./api/?action=check')
        if (typeof data?.steamid !== 'string') throw new Error('Invalid session')
        session.value = { ...session.value, ...data }
      } catch (error) {
        profileError.value = true
      }
    }

    onMounted(async () => {
      const query = new URLSearchParams(document.location.search).get('page')
      globalThis.addEventListener?.('popstate', () => {
        const id = new URLSearchParams(document.location.search).get('page')
        page.value[0] = tabs.some(t => t.id === id) ? id : 'skins'
      })
      if (['knifes', 'skins', 'agents', 'musics', 'gloves', 'pins'].includes(query)) {
        page.value[0] = query
      }

      await checkUser()

      await loadPage(page.value[0])
      loaded.value = true
    })

    watch(() => page.value[0], name => {
      if (!loaded.value || !name) return
      loadPage(name)
      const url = new URL(location)
      if ((url.searchParams.get('page') || 'skins') === name) return
      url.searchParams.set('page', name)
      history.pushState({}, '', url)
    })

    return {
      tabs, active, setTab, group, groups, showHearts, hearts, toggleHeart, clearFilters,
      dark, weaponCards, shortName, featured, highlight, slide, step, startSwipe, finishSwipe, inspect,
      otherItems, dialogs, isChosen, moreInfo, toast, loginNeeded,
      lang,
      loaded,
      mobile,
      page,
      modalSkin,
      validateSeed,
      validateWear,
      openModalSkin,
      closeModalSkin,
      onModalSkinSearch,
      onModalSkinSelect,
      modalSkinSearchResultItems,
      modalSticker,
      openModalSticker,
      closeModalSticker,
      onModalStickerSearch,
      onModalStickerSelect,
      modalStickerSearchResultItems,
      modalKeychain,
      openModalKeychain,
      closeModalKeychain,
      onModalKeychainSearch,
      onModalKeychainSelect,
      modalKeychainSearchResultItems,
      tabAgentsTeam,
      tabGlovesTeam,
      tabKnifeTeam,
      tabMusicTeam,
      tabPinsTeam,
      tabSkinsTeam,
      profileError, loadError,
      loadPage,
      catalogBusy,
      stickerError,
      saveError,
      saving,
      currentKnife,
      currentGlove,
      currentMusic,
      currentPin,
      session,
      knifeSearchInput,
      weaponSearchInput,
      glovesSearchInput,
      musicsSearchInput,
      pinsSearchInput,
      agentsSearchInput,
      weapons,
      defIndexes,
      knives,
      stickers,
      keychains,
      skins,
      pins,
      weaponsFiltered,
      knivesFiltered,
      glovesFiltered,
      musicsFiltered,
      pinsFiltered,
      agentsFiltered,
      setMusic,
      setPin,
      setKnife,
      setAgent,
      setGlove,
      setSkin,
      setSticker,
      setKeychain
    }
  }
})
app.use(vuetify)
app.mount('#app')
