// Cartigan • original synthesised scores and UI cues. No recordings or network access.
(() => {
  'use strict';
  const prefs={cueStyles:{},pulseLevels:{},eq:{},bambooPiano:false,music:false,sfx:true,haptics:true,theme:'Lagoon',track:'Auto',musicVolume:65,sfxVolume:75,vibration:60,ambience:'Off',ambienceVolume:40};
  // Semitones from the score's tonic, onset, duration, peak, then optional
  // attack, overtone level and initial pitch offset. Times are in seconds.
  const reduced=window.matchMedia?.('(prefers-reduced-motion: reduce)');
  const cues={
    // A rounded low tap for the folder, a shorter fifth for the cartridge.
    browse:[[-12,0,.058,.048,.003,.11,3.8],[0,.004,.096,.045,.006,.06],[7,.016,.071,.016,.007,0]],
    move:[[-5,0,.047,.036,.003,.075,2.2],[7,.003,.079,.043,.005,.047],[19,.012,.041,.005,.004,0]],
    // Open and return share a three-note figure in opposite directions.
    open:[[0,0,.132,.056,.004,.105],[7,.038,.162,.048,.006,.08],[12,.081,.191,.025,.009,.044]],
    back:[[12,0,.091,.023,.004,.045],[7,.026,.107,.038,.005,.08],[0,.063,.165,.054,.007,.09],[-12,.064,.117,.031,.006,0]],
    // Quick lifts a ninth over the same root. Bank changes echo its last two notes.
    quickOpen:[[-12,0,.161,.048,.004,.14,1.4],[0,.021,.19,.052,.006,.1],[7,.058,.204,.04,.008,.09],[14,.096,.24,.024,.012,.055],[19,.103,.19,.008,.014,0]],
    bank:[[7,0,.073,.039,.004,.1],[14,.026,.109,.023,.006,.05],[-5,0,.078,.022,.004,0]],
    folder:[[-12,0,.115,.057,.003,.12,2.5],[0,.012,.167,.058,.006,.085],[7,.052,.202,.042,.008,.075],[12,.096,.228,.028,.009,.055],[19,.1,.169,.009,.014,0]],
    // Release the tab, lift the glass notes, then seat the selected
    // cartridge with the same fifth as a cursor tap.
    unfold:[[-12,0,.075,.054,.003,.12,4],[0,.013,.127,.043,.006,.08],
      [7,.074,.149,.035,.008,.07],[14,.142,.163,.023,.01,.05],[16,.195,.152,.014,.011,.03],
      [-5,.274,.061,.033,.003,.08,2.4],[7,.277,.099,.024,.005,.045]],
    // Fold down to the tonic and let a quiet octave ring behind the latch.
    fold:[[16,0,.085,.016,.006,.04],[14,.028,.096,.019,.007,.05],[7,.076,.124,.03,.008,.055],
      [0,.134,.156,.041,.009,.073],[-12,.205,.102,.054,.003,.16,3.4],[0,.209,.12,.024,.005,.056]],
    page:[[-5,0,.093,.039,.004,.09],[2,.026,.119,.041,.006,.09],[9,.064,.145,.026,.008,.06]],
    launch:[[-19,0,.104,.091],[-12,.042,.127,.072],[0,.106,.232,.061],[4,.163,.245,.05],[7,.202,.32,.044],[14,.254,.41,.031]],
    seat:[[-24,0,.117,.075,.003,.18],[-12,.013,.121,.066,.003,.11],[0,.032,.18,.047,.006,.085],[12,.039,.145,.018,.01,.045]],
    journal:[[-12,0,.151,.045],[-5,.027,.177,.039],[4,.066,.219,.036],[9,.097,.204,.024]],
    stamp:[[-19,0,.094,.074],[-7,.008,.081,.032],[7,.058,.126,.04],[12,.075,.155,.031]],
    boot:[[-12,0,.55,.076],[-5,.108,.48,.06],[2,.203,.59,.054],[4,.298,.66,.053],[12,.48,.73,.04],[19,.49,.62,.018]],
    favorite:[[4,0,.16,.07],[9,.07,.19,.062],[14,.14,.28,.046],[16,.21,.42,.038]],
    error:[[-8,0,.12,.072],[-13,.127,.2,.067]]
  };
  const pulses={browse:7,move:7,open:14,quickOpen:11,bank:6,folder:18,unfold:15,fold:7,page:9,back:10,launch:28,seat:15,journal:9,stamp:23,boot:12,favorite:20,error:35};
  // Root + three-note electric piano shells. The melody supplies the missing
  // colours. A dot in a phrase means the player takes a breath.
  const chords={
    C:[-24,-5,2,4], C6:[-24,-3,2,4], F:[-19,-3,0,7], Fm:[-19,-4,0,5],
    Dm:[-22,-3,0,5], Em:[-20,-5,-1,2], Am:[-15,-5,0,4], D:[-22,-3,0,6],
    G:[-17,-5,-1,2], G7:[-17,-1,2,5], E7:[-20,-4,-1,2], Bb:[-26,-5,-2,2],
    Cmaj9:[-24,-1,2,4], G9:[-17,-7,-3,-1], G9sus:[-17,-7,-3,0],
    Cmaj7:[-24,-5,-1,4], Fmaj7:[-19,-3,0,4], Dm9:[-22,-7,0,4], Am9:[-15,-5,-1,0],
    Gsus:[-17,-5,0,2], G6:[-17,-1,2,4], Fm6:[-19,-4,0,2],
    'C/E':[-20,-5,0,4], 'G/B':[-25,-5,-1,2], 'D/F#':[-18,-3,0,2], 'Am/G':[-17,-3,0,4]
  };
  const scale=[0,0,2,4,5,7,9,11,12,14,16,17,19];
  // Each bar holds six or eight eighth notes.
  function song(key,bpm,swing,style,harmony,lead,reprise){
    const progression=names=>names.split(' ').map(k=>chords[k]);
    return {key,bpm,swing,style,shine:.13,harmony:progression(harmony),lead:lead.split(' '),
      reprise:reprise&&progression(reprise)};
  }
  const scores={
    // Pearl Mint. A rising fourth falls back by step to open the phrase.
    // The last eight bars leave space for the first note of the next pass.
    'Harbor Lights':song(3,88,.095,'harbor',
      'Cmaj9 G/B Am9 C/E Fmaj7 Em Dm9 G9sus C6 Em Am9 G6 Fmaj7 Fm6 C/E G9 '+
      'Dm9 Em Fmaj7 Gsus Am9 C/E Dm9 G9 Cmaj9 G/B Am9 Em Fmaj7 G9sus C6 G9',
      '...3.6.5 2....3.. 1..3..5. ........ .6.5..3. 2..3..5. 4.3..2.. ........ '+
      '...3.6.5 7....5.. 8...9.8. 5....3.. 6..5..3. 4...2... 3....... ......35 '+
      '6....4.. 7....5.. 8...6.5. 2....... 3..5.8.. 7..5..3. 4....6.. 2.....5. '+
      '...3.6.5 2....3.. 8..6..5. 3....... .6.5..3. 4.2..5.. 1....... ......2.',
      'Am9 Em Fmaj7 C/E Dm9 G6 Fmaj7 G9 Cmaj7 G/B Fmaj7 C/E Dm9 Fm6 C6 E7 '+
      'Fmaj7 Em Am9 G/B C6 G6 Dm9 G7 Am9 G6 Fmaj7 C/E Dm9 G9sus Cmaj9 G9'),
    Tidepool:song(2,96,.16,'bossa',
      'C6 Em F G7 Em Am Dm G7 F Fm Em Am Dm G7 C6 G',
      '3..5.6.8 .7..5... 6..5.3.2 ...2..5. 7.5..3.. .6..53.. 4..6..8. 7....5.. 6.8..9.. 8...54.. 3..5.7.9 .8..6... 4..6..32 .5....2. 3..2.1.. ......52'),
    'Petal Post':song(5,113,.04,'waltz','F G Em Am Dm G C6 C',
      '6.8.9. 7..5.2 3..75. .36... 4.6.8. 9..75. 6.53.. 2.1...'),
    'Polar Lights':song(2,82,.08,'cloud','C Em Am G F Em Dm G7 C Em F Fm C D G7 C6',
      '3...5.6. .7..5... 6.8...3. ..2...5. 6..5.3.. 2...3... 4..6..8. .7....2. 3...5.8. .9..7... 8..6..5. .4...... 3..5..32 .6...5.. 4.2...7. 8.......'),
    'Citrus Circuit':song(4,122,.08,'pop','C6 G Am F C6 Em F G7',
      '3.5.688. 7..5.29. 8.6..53. .4.6.5.. 3.5.689. A..753.. 6.4..2.1 .25.7...'),
    'Quiet Orbit':song(-3,75,.23,'keys','Dm G Em Am F Fm C6 C',
      '..4..6.. .7..5..2 .3....5. 6...83.. .4..6... .8...4.. 3.2..1.. .....5..'),
    'Glass Garden':song(1,99,.03,'harp','F C G Am F D G C',
      '...8..6. 5....3.. ..7..9.. .8.6.... ...A..8. 9....6.. ..5..2.. .3.1....'),
    // Mint Waves. The three-note pickup returns over a walking bass.
    // A borrowed minor fourth carries the answer back to B major.
    'Bamboo Rain':song(-1,87,.047,'wood',
      'C6 G/B Am9 C/E Fmaj7 Em Dm9 G9sus Cmaj9 Em Am9 G6 Fmaj7 Fm6 C6 G9 '+
      'Am9 Am/G Fmaj7 C/E Dm9 C/E Fmaj7 G9 C6 G/B Am9 Em Dm9 G9sus Cmaj9 G9sus',
      '.3.56. 5...2. 3.2..1 ...... .6.58. 7..5.. 4.3.2. ...... '+
      '.3.58. 7..5.3 6.8..9 5..... .6.53. 4..2.. 3..... ...... '+
      '8..9.. 8....5 6..5.. ...... 4..6.8 7..5.. 6.5..3 ....2. '+
      '.3.56. 5...2. 3.2..1 ...... 4.6..8 5.4.2. 1..... ......',
      'Fmaj7 Em Am9 Cmaj7 Dm9 G6 Fmaj7 G9 Am9 G/B Fmaj7 C/E Dm9 Fm6 Cmaj9 G9sus '+
      'Fmaj7 G6 Am9 Em Dm9 C6 Fmaj7 G7 Am9 G6 C/E Fmaj7 Dm9 G9 C6 G9sus'),
    // Pearl Waltz. Opening call, rising answer, bridge, then a quiet return.
    'Pearl Waltz':song(-1,87,.05,'pearl',
      'C6 Em Dm G7 F Em Dm G7 Am Em F C Dm G7 C6 C6',
      '5..6.8 7.5... 4..3.2 5..... 6..8.9 7..5.. 4.6.8. 7...5. 8..9.A 9.75.. 6..5.4 3...5. 4..6.8 7.5..2 3..2.1 ......'),
    'Neon Ferry':song(-2,110,.13,'pulse','Am G F Em Am C6 Bb G7',
      '..6.68.9 .7..5.2. .4..65.3 ..7..... ..6.68.A .9..8.5. .4..21.4 ..2.5...'),
    'Rainy Patio':song(5,101,.11,'patio',
      'F Em Dm G7 C6 Am Dm G7 F Fm Em Am Dm G7 C6 C6',
      '6..5.3.. .7..5..3 4..6..8. 7....52. 3..5.8.. .6.5..3. 4..3.2.. ...5..7. 8..9..A. 8....54. 3..5.7.9 8..6.... .4..6.8. 7..5.2.. 3...1... .....35.'),
    'Lunar Glass':song(-3,72,0,'lunar',
      'Am F C G Am F Dm Em F G Am Em Dm F G G',
      '..8...5. ....6... 3....5.. ..2..... ..8...9. A.....8. ..6...4. 3....... 6...8... ..9...B. A.....8. ....7... 6..4.... .3....6. 5.....2. ......7.'),
    'Pixel Relay':song(2,119,.045,'relay',
      'Am Em F G Am Em Dm G7 F C Dm Am F G Em E7',
      '6..83.56 7.5..3.. 46.8..9. ..7.5.2. 6..83.58 7.9..75. 4..6.84. ..5.7... 8..A.89. 5.3..5.. 64.2..4. ..3.5.6. 8..A.8.6 7.5..9.. 7..53..2 3....37.'),
    'Amber Hours':song(-1,84,.025,'amber',
      'C G Am Em F C Dm G7 C Em F Fm C G7 C6 G',
      '3..5.. 2...7. 6.5.3. ...2.. 4..6.8 5....3 2..4.. 5..... 8..9.A 7...5. 6.8... 5..4.. 3...5. 4.2..7 8..... ...52.'),
    // Two views from one carriage. The evening bell stretches the opening
    // four notes of the daytime tune across a longer bar.
    'Spring Ticket':song(2,102,.018,'spring',
      'C6 G/B Am Em Fmaj7 C/E Dm9 G7 C6 E7 Am C/E F G6 C6 Gsus '+
      'Fmaj7 G Em Am Dm9 D/F# Gsus G7 C6 G/B Am Am/G Fmaj7 Fm6 C6 G7',
      '3.5.69 7..5.2 3..6.8 7.53.. 4.6.8. 5..3.. 2.4.65 2....5 '+
      '3.5.69 7..9.A 8..6.5 3...5. 6.8.9. 7.5..2 3..... ...2.3 '+
      '6..8.A 9.75.. 7..9.A 8..6.. 4.6.8. 9..6.. 5..8.9 7...52 '+
      '3.5.69 7..5.2 3.6.8. A..8.. 6.5.3. 4..2.. 1..... ...5.2',
      'Cmaj7 Em Fmaj7 Em Dm9 C6 Dm G6 Am E7 Fmaj7 C6 Dm9 G7 Cmaj7 G '+
      'Dm9 G6 Cmaj7 Am9 Dm D Gsus G7 C6 Em Fmaj7 Am Dm9 Fm6 C6 Gsus'),
    'Last Train':song(-4,78,.055,'lantern',
      'Am9 Am/G Fmaj7 C/E Dm9 Am Gsus E7 Am9 Em Fmaj7 C6 Dm G7 Cmaj7 E7 '+
      'Fmaj7 G6 Em Am F D/F# Gsus G7 Am Em Fmaj7 C/E Dm9 Fm6 Am E7',
      '3..5.6.9 8....6.. 5..3.... ....2.3. 4...6..8 6....3.. 2...5... ....7.9. '+
      '8..6..5. 3....7.. 6..8..A. 9....5.. 4...6... 7..5.2.. 3....... ...3.5.7 '+
      '8....A.. 9..7..5. 7....9.A 8..6.... 4...8..9 A...9..6 5...8... 7....2.. '+
      '3..5.6.9 7....5.. 6..3.... ....2.3. 4...6..8 5....4.. 3....... ......7.',
      'Fmaj7 Am C6 Em Dm9 Fmaj7 G E7 Am Cmaj7 Dm9 C/E F G6 C6 E7 '+
      'Dm9 G Cmaj7 Am/G Dm D Gsus G7 Am9 G/B Fmaj7 C6 Dm Fm6 Am9 E7'),
    // Morning pair. The dotted 6/8 line echoes the first three rising notes
    // of the slower 4/4 theme. Both return with a second bass line.
    'Mint Sunrise':song(3,92,.065,'morning',
      'Fmaj7 G6 Cmaj7 Am9 Dm9 Gsus C6 C/E Fmaj7 Fm6 Em Am Dm9 D/F# Gsus G7 '+
      'Am G/B Cmaj7 C/E Fmaj7 Em Dm9 G7 Fmaj7 G6 C6 Am9 Dm9 G7 Cmaj7 C6',
      '6..8.9.. 7....5.. ..3.57.. .6..3... 4..6..8. .95..2.. 3..2.1.. ......35 '+
      '6..8.9.. 8..4..2. 3.5..7.. 8...63.. ..4..68. 9...6... 5..8.9.. ...7..52 '+
      '8...6.8. 9..7.5.. A..9.8.. ..5.3... 6.8..9.A 7...5.3. 4..6..8. 7..5..2. '+
      '6..8.9.. 7...5.7. 8....53. ..6.8... 4..6.8.. 7..5..32 1....... .....3.5',
      'Dm9 Em Am9 C/E Fmaj7 G6 Em Cmaj7 Dm9 Fm6 C/E Fmaj7 Dm9 D G7 E7 '+
      'Fmaj7 G6 Em Am Dm9 C/E Fmaj7 G7 Am9 G/B Cmaj7 Fmaj7 Dm Gsus C6 Cmaj7'),
    'Dewdrop Lane':song(5,107,.012,'morning',
      'C6 G/B Am9 Em Fmaj7 C/E Dm9 G7 C6 G/B Am9 Am/G Fmaj7 Fm6 C6 G '+
      'Dm9 G7 Em E7 Am9 Am/G D/F# Gsus C6 G/B Am9 Em Fmaj7 G7 C6 C6',
      '6.89.. 7..52. 3.6.8. 7...5. 4..6.8 5..3.. 2.46.8 7...5. '+
      '6.89.. 7.59.. A.8.6. 5....3 4.68.. 9..42. 3..21. ....52 '+
      '4..6.8 9.75.. 3..5.7 9.7... 8.6.3. 5..83. 6.89.. 5..2.. '+
      '6.89.. 7..52. 3.68.. 7...5. 6.8.9. 7..532 1..... ...3.5',
      'Fmaj7 G6 Cmaj7 Em Dm9 C6 Fmaj7 G7 Am9 G6 C6 Em Dm9 Fm6 C/E G7 '+
      'Fmaj7 Gsus C/E E7 Fmaj7 Am/G D G7 Fmaj7 G6 Am C/E Dm9 Gsus Cmaj7 C6'),
    // D major. The second pass takes a different bass route through the same tune.
    'Seafoam Steps':song(2,96,.115,'seafoam',
      'Cmaj9 Em Fmaj7 C/E Dm9 G9 C6 Gsus Am9 Em Fmaj7 C/E Dm9 Fm6 C6 E7 '+
      'Am9 Am/G Fmaj7 Em Dm9 D/F# G9sus G7 Cmaj9 Em Fmaj7 C/E Dm9 G9 C6 G9sus',
      '5..3.2.. 7....5.. 6.8..56. 3....... 4..6.89. 7....2.. 3...65.. ...2..3. '+
      '5..3.2.. 7..5..7. 8.A..9.. 5....3.. 4..6.8.. 9...4.2. 3....... .....3.7 '+
      '8....A.. 9.8..6.. 8....5.6 7...3... 4..6..8. 9....6.. 5..4.6.. ..7..2.. '+
      '5..3.2.. 7....5.. 6.8..9.A 5....3.. 4..6.8.. 7..5..2. 3....... .....2.4',
      'Am9 G/B Dm9 Cmaj7 Fmaj7 G6 Am9 G9 Cmaj9 Em Dm9 Am9 Fmaj7 Fm6 C/E E7 '+
      'Fmaj7 Dm9 Am9 G/B Dm9 D G9sus G7 C/E G6 Dm9 Am9 Fmaj7 G9 C6 G7'),
    // E-flat, 6/8. The returning tune leans into the relative minor.
    'Firefly Hill':song(3,80,.024,'firefly',
      'Cmaj9 Em Fmaj7 C/E Dm9 Am9 Fmaj7 G9sus Cmaj9 G/B Am9 Em Fmaj7 Dm9 G9sus G7 '+
      'Am9 Am/G Fmaj7 C/E Dm9 Fm6 Gsus G7 Cmaj9 Em Fmaj7 C/E Dm9 G9 C6 G9sus',
      '3..5.2 2..... 1..3.4 3..... 2..4.6 5..3.. 1..6.. 5....2 '+
      '3..5.8 7..... 8..5.3 2..3.. 4..6.8 9..6.. 5..... ...4.2 '+
      '3....5 8..9.. A..8.6 5..3.. 4..2.. 1..... 2....4 5..... '+
      '3..5.2 2..... 1..3.4 5..3.. 2..4.6 5..2.. 1..... ....2.',
      'Am9 G/B Fmaj7 Am9 Dm9 C/E Fmaj7 G7 C6 Em Fmaj7 G/B Dm9 Fmaj7 Gsus E7 '+
      'Am9 C/E Fmaj7 Em Dm9 Fm6 G9sus G9 Am9 G6 Fmaj7 C6 Dm9 G9 Cmaj9 G9sus'),
    // B-flat, 4/4. A rising pluck answers a falling pair of wind bells.
    'Windbell Bay':song(-2,88,.055,'windbell',
      'C6 G/B Am9 Em Fmaj7 C/E Dm9 G9sus Cmaj9 Em Am9 G6 Fmaj7 C/E Dm9 G9 '+
      'Dm9 Em Fmaj7 Am9 Dm9 Fm6 G9sus G7 C6 Em Fmaj7 C/E Dm9 G9 C6 G9sus',
      '.5.3..2. 2.....5. .8.6..5. 3....... .6.4..3. 3..5.... 2...4..6 5....... '+
      '.5.3..2. 7.....5. .8.6..5. 3.....2. .6.8..A. 9..8..5. 6....4.. 2.....3. '+
      '4....6.. 5..7.... 8..A..9. 8....... 6....4.. 2..1.... 2...5..6 5.....2. '+
      '.5.3..2. 2.....5. .8.6..5. 3....5.. .6.4..3. 2..5..7. 8....... ......2.',
      'Am9 Em Fmaj7 C/E Dm9 Am9 Fmaj7 G9sus C6 G/B Fmaj7 C/E Dm9 Am9 Fmaj7 E7 '+
      'Dm9 G/B Cmaj9 Am9 Fmaj7 Fm6 Gsus G9 Am9 G/B Fmaj7 C6 Dm9 G9 Cmaj9 G9sus'),
    // D major, late-night 4/4. A falling IV–iii–ii–I hook over a dusty kick.
    // The bridge climbs to the high third, then the hook returns over a new
    // bass route. Each bar's melody sits on a chord tone or a ninth.
    'Window Seat':song(2,78,.19,'lofi',
      'Fmaj7 Em Dm9 Cmaj9 Fmaj7 Em Am9 G9sus Fmaj7 Em Am9 Am/G Dm9 G9sus Cmaj9 C6 '+
      'Am9 Em Fmaj7 Cmaj7 Dm9 Em Fmaj7 G9sus Fmaj7 Em Dm9 Cmaj9 Fmaj7 Em G9sus Cmaj9',
      '5..6.8.. 7...5... 6..5.3.. 2.....35 6..5.6.8 9...7... 8..7.5.. 6....... '+
      '5..6.8.. 7...A... 9..8.7.. 8....... 6..8.A.. 9...8... 7..5.3.. 3....... '+
      '..8.9.A. C..A.7.. A...8... 7.....56 8..6.8.9 7...5... 6..5.3.. 2...4... '+
      '5..6.8.. 7...5... 6..5.3.. 2.....35 6..8.A.. 9...7... 8..6.5.. 3....2..',
      'Dm9 Am9 Fmaj7 C/E Dm9 G6 Fmaj7 G9 Dm9 C/E Dm9 C/E Fmaj7 G9sus Am9 C6 '+
      'Fmaj7 C/E Dm9 Am9 Fmaj7 Am9 Dm9 G9sus Dm9 Am9 Fmaj7 C/E Dm9 G6 Fmaj7 Cmaj9')
  };
  const tracks=Object.freeze(['Auto',...Object.keys(scores)]);
  function auto(){
    const theme=String(prefs.theme).toLowerCase();
    if(theme==='sakura local')return 'Spring Ticket';
    if(theme==='lantern line')return 'Last Train';
    if(theme==='cloud harbor')return 'Rainy Patio';
    if(theme==='dusk harbor')return 'Amber Hours';
    if(theme==='pearl mint')return 'Harbor Lights';
    if(/cosmos|aero|cloud parade/.test(theme))return 'Tidepool';
    if(/neon|electric|arcade|volt|cyber/.test(theme))return 'Neon Ferry';
    if(/graphite|ink|slate|onyx|contrast|mono/.test(theme))return 'Quiet Orbit';
    if(/night|dark|eclipse|lunar|cosm|nova|star|aurora|ice/.test(theme))return 'Polar Lights';
    if(/citrus|sun|ember|gold|lemon|mango|orange/.test(theme))return 'Citrus Circuit';
    if(/sakura|rose|pink|peach|coral|petal/.test(theme))return 'Petal Post';
    if(/forest|mint|leaf|sage|matcha|moss|green/.test(theme))return 'Bamboo Rain';
    if(/violet|lavender|lilac|glass|plum|purple/.test(theme))return 'Glass Garden';
    return 'Tidepool';
  }
  const selected=()=>tracks.includes(prefs.track)&&prefs.track!=='Auto'?prefs.track:auto();
  let ctx,musicBus,fxBus,timer,pending=false,lastMove=-Infinity;
  let beds=[],nativePaused=false;
  // Android can pause the host while its WebView is still visible.
  const blocked=()=>nativePaused||document.hidden;
  const frequencies=Object.freeze([100,320,1000,3200,10000]);
  const bands=eq=>frequencies.map((_,i)=>{
    const db=eq?.bands?.[i];
    return Number.isFinite(db)?Math.max(-6,Math.min(6,Math.round(db))):0;
  });
  // Route correction is independent of the listener's five-band tuner. Both
  // use dB at the same centers so a single smoothed chain handles the dry
  // score, its stereo reflections, and every menu cue.
  const profiles=new Map([
    //            100    320    1k   3.2k   10k
    ['off',     [   0,    0,    0,    0,    0]],
    ['speaker', [-4.5,    1,   -1,  1.5,   -1]],
    ['clarity', [-1.5, -1.2,    0,  1.6,   .5]],
    ['warm',    [ 1.8,    1,    0,   -1, -1.4]],
    ['night',   [  -3,  -.8,   .5,   -1,   -3]],
    ['bass', [3.6, 1.6, -0.6, -1.8, -0.8]],
    ['detail', [-4, -3, 1.8, 2.1, -0.3]],
    ['soft', [-0.2, 0.8, 0.3, -1.6, -4.5]],
    ['arcade', [2.5, 0, -2.3, 0.5, 2.2]]
  ]);
  let profile='off';
  function setDSP(id){
    const next=profiles.has(id)?id:'off';
    if(next!==profile){
      profile=next;
      // A route event must never start playback or wake a suspended context.
      if(mix)tune();
    }
    return profile;
  }
  let mix,filters=[],lastSample=-Infinity;
  function equalizer(){
    mix=ctx.createGain();
    mix.gain.value=0;
    musicBus.connect(mix);
    fxBus.connect(mix);
    let node=mix;
    if(ctx.createBiquadFilter){
      filters=frequencies.map((hz,i)=>{
        const filter=ctx.createBiquadFilter();
        filter.type=i===0?'lowshelf':i===4?'highshelf':'peaking';
        filter.frequency.value=hz;
        filter.Q.value=1;
        node.connect(filter);
        node=filter;
        return filter;
      });
    }
    node.connect(ctx.destination);
  }
  function tune(){
    const correction=profiles.get(profile),now=ctx.currentTime;
    const db=bands(prefs.eq).map((gain,i)=>gain+correction[i]);
    // Reserve headroom for overlapping boosts in the combined response.
    // Night also lowers the full mix, even on hosts without tone filters.
    const reserve=filters.length?Math.max(0,...db)*1.5:0;
    const trim=reserve+(profile==='night'?6:0);
    mix.gain.setTargetAtTime(10**(-trim/20),now,.018);
    filters.forEach((filter,i)=>filter.gain.setTargetAtTime(db[i],now,.018));
  }
  function sample(){
    if(blocked()||!prefs.sfx||!prefs.sfxVolume)return false;
    unlock();
    if(!ctx||!filters.length)return false;
    if(ctx.currentTime-lastSample<1.45)return true;
    lastSample=ctx.currentTime;
    frequencies.forEach((hz,i)=>{
      const note=12*Math.log2(hz/261.625565);
      tone(fxBus,note,lastSample+.2+i*.24,.28,[.078,.068,.048,.034,.021][i],.025,0);
    });
    return true;
  }
  function tone(bus,note,at,length,peak,attack=.005,shine=.13,wave='sine',drop=0){
    const hz=261.625565*2**(note/12);
    const env=ctx.createGain(),g=env.gain;
    g.setValueAtTime(0,at);
    g.linearRampToValueAtTime(peak,at+attack);
    g.exponentialRampToValueAtTime(peak*.23,at+attack+(length-attack)*.45);
    g.exponentialRampToValueAtTime(.00001,at+length);
    env.connect(bus);
    const osc=ctx.createOscillator();
    osc.type=wave;osc.frequency.value=hz;
    if(drop&&osc.frequency.exponentialRampToValueAtTime){
      osc.frequency.setValueAtTime(hz*2**(drop/12),at);
      osc.frequency.exponentialRampToValueAtTime(hz,at+length*.46);
    }
    osc.connect(env);
    osc.start(at);osc.stop(at+length);
    if(shine>0){
      const overtone=ctx.createOscillator(),glint=ctx.createGain();
      overtone.frequency.value=hz*2.002;
      glint.gain.setValueAtTime(shine,at);
      glint.gain.exponentialRampToValueAtTime(.0001,at+length*.47);
      overtone.connect(glint).connect(env);
      overtone.start(at);overtone.stop(at+length*.48);
    }
  }
  // One short, repeatable brush sample and two delay taps for the entire mix.
  // No live microphone, reverb asset or continually running oscillator.
  let brush;
  function room(){
    if(!ctx.createBuffer||!ctx.createBufferSource)return;
    brush=ctx.createBuffer(1,Math.floor(ctx.sampleRate*.18),ctx.sampleRate);
    const data=brush.getChannelData(0);
    let seed=714,prior=0;
    for(let i=0;i<data.length;i++){
      seed=Math.imul(1664525,seed)+1013904223|0;
      const v=seed/2147483648;
      data[i]=(v-prior)*Math.exp(-5*i/data.length);
      prior=v;
    }
    if(!ctx.createDelay||!ctx.createStereoPanner)return;
    for(const [seconds,pan] of [[.102,-.67],[.159,.67]]){
      const tap=ctx.createDelay(.2),wet=ctx.createGain(),side=ctx.createStereoPanner();
      tap.delayTime.value=seconds;wet.gain.value=.11;side.pan.value=pan;
      musicBus.connect(tap).connect(wet).connect(side).connect(mix);
    }
  }
  function sweep(bus,at,peak,rate=1){
    if(!brush)return;
    const src=ctx.createBufferSource(),level=ctx.createGain();
    src.buffer=brush;level.gain.value=peak;
    if(src.playbackRate)src.playbackRate.value=rate;
    src.connect(level).connect(bus);
    src.start(at);
  }
  // A low pluck and rolled piano support a single legato line. In the reprise
  // the piano answers only in the rests, leaving the melody in the foreground.
  const arc=[.86,.79,.85,.72,.94,.85,.99,.77,1.04,.94,.91,.79,.95,.86,.74,.65];
  const replies=[0,3,0,2,0,3,0,2,0,0,0,0,0,0,0,5];
  function waltz(s,bar,j,answer,hit,unit){
    const chord=s.harmony[bar],phrase=s.lead[bar],strength=arc[bar];
    if(j===0)hit(chord[0],0,4.8,.09*strength,.02,.32);
    // Stagger the chord. Keep the midpoint lighter and leave the last beat open.
    if(j===2||j===4&&bar%4!==3){
      for(let k=1;k<4;k++){
        const note=chord[k]+(answer&&k===1?12:0);
        hit(note,.016*(k-1),j===2?3.8:2.6,(j===2?.027:.017)*strength,.014,.12);
      }
    }
    const d=phrase[j];
    if(d!=='.'){
      let span=1;
      while(j+span<6&&phrase[j+span]==='.')span++;
      const pitch=scale[parseInt(d,16)]+12;
      const amp=strength*(j===0?.062:j%2?.042:.051);
      // Let the final tonic ring across the bar line.
      const beats=bar===14&&j===5?6.6:span*1.25+.55;
      hit(pitch,.009,beats,amp,.028,.085);
      hit(pitch-12,.018,beats*.87,amp*.42,.038,.13);
      hit(pitch+19,0,.48,amp*.065,.006);
    }
    if(j===3&&replies[bar]&&(answer||bar===15)){
      hit(scale[replies[bar]],0,2.85,.031*strength,.015,.25);
      hit(chord[1],unit*1.05,2.2,.019*strength,.009,.18);
    }
  }
  // Nylon strings and brushes, a slowly blooming glass choir, clipped drums,
  // or alternating thumb and fingers. Each reprise changes the accompaniment.
  function quartet(s,bar,j,answer,hit,unit,bus,at){
    const chord=s.harmony[bar],bass=chord[0],fifth=bass+(bass>=-16?-5:7);
    const d=s.lead[bar][j],pitch=d==='.'?null:scale[parseInt(d,16)];
    const level=arc[bar];
    if(s.style==='patio'){
      if(j===0||j===4||j===7&&bar%2)hit(j===4?fifth:bass,0,j===7?1:3.8,j?.071:.099,.014,.26);
      if((bar%2?'..x..x.x':'x..x..x.')[j]==='x'){
        for(let k=1;k<=3;k++)hit(chord[k]+(answer&&k===1?12:0),k*.011,2.5,.024*level,.007,.31);
      }
      if(j%2)sweep(bus,at,j===3?.009:.004);
      if(j===2||j===6)hit(1,.003,.25,.018,.002,.37);
      if(pitch!==null){
        hit(pitch+12,.008,3.2,.049*level,.012,.13);
        hit(pitch+31,0,.66,.007*level,.005);
        if(answer)hit(pitch,.021,2.8,.018,.022,.17);
      }
    }else if(s.style==='lunar'){
      if(j===0){
        hit(bass,0,10,.087,.18,.21);
        for(let k=1;k<=3;k++){
          hit(chord[k],.03*k,11,.037*level,.49,.08);
          hit(chord[k]+.045,.06*k,10,.019*level,.71);
        }
      }
      if(j===4)hit(fifth,.023,6,.054,.18,.12);
      if(pitch!==null){
        hit(pitch+12,0,6.5,.052*level,.062,.085);
        hit(pitch+31,.003,1.85,.006,.009);
        hit(pitch+12,unit*1.5,4,.013,.121);
      }else if(answer&&j===3)hit(chord[2]+12,.01,6,.027,.24,.13);
    }else if(s.style==='relay'){
      const fill=bar%4===3;
      if(j===0||j===5||answer&&j===3)tone(bus,-27,at,.16,.078,.002,0,'sine',15);
      if(j===2||j===6){
        tone(bus,-7,at,.092,.035,.002,.22,'sine',5);
        sweep(bus,at,.023);
      }
      if(j%2)sweep(bus,at,.008);
      if(fill&&j>=6)sweep(bus,at+unit*.5,.012);
      if(j===0||j===3||j===5||j===7)hit(j===3?fifth:j===7?bass+12:bass,.011,1.8,.084,.009,.36);
      if(j===1||j===4||j===6&&answer){
        for(let k=1;k<=3;k++)hit(chord[k],.004*k,1.26,.026,.008,.22);
      }
      if(pitch!==null){
        tone(bus,s.key+pitch+12,at+.006,unit*1.8,.054*level,.01,.09,'triangle');
        if(answer&&j%2===0)hit(pitch,unit*.5,.92,.021,.008,.16);
      }
    }else{
      const hand=answer?[0,3,2,1,2,3]:[0,1,2,3,2,1];
      if(j===0||j===3)hit(j?fifth:bass,0,4.8,j?.054:.09,.021,.21);
      if(j)hit(chord[hand[j]],.009,3.6,.043*level,.011,.27);
      if(pitch!==null){
        hit(pitch+12,.02,4.5,.05*level,.034,.08);
        hit(pitch,0,3.9,.03*level,.018,.18);
      }else if(answer&&j===5)hit(chord[3]+12,0,2.1,.015,.012,.16);
    }
  }
  // A 32-bar journey and a second pass with a new bass line and harmony.
  // The two rail taps share the existing brush buffer and leave the end
  // of every phrase clear. All delays follow the score's clock.
  function railway(s,bar,j,answer,hit,unit,bus,at){
    const day=s.style==='spring',half=day?3:4;
    const [bass,low,mid,top]=(answer?s.reprise:s.harmony)[bar];
    const phrase=s.lead[bar],bridge=bar>=16&&bar<24;
    const level=arc[bar%16]*(bridge?1.08:1);
    if(j===0)hit(bass,0,day?4.45:9.5,day?.083:.092,day?.019:.102,day?.28:.19);
    if(day){
      // Lift the second beat with a short, reversed guitar roll on the way home.
      if(j===1||j===half+1){
        const up=answer===(j===1),gain=level*(j===1?.025:.019);
        hit(up?low:top,.005,2.65,gain,.008,.24);
        hit(mid,.018,2.7,gain,.009,.23);
        hit(up?top:low,.032,2.8,gain,.01,.22);
      }
      if(j===half)hit((low-12===bass?mid:low)-12,0,2.8,.054,.012,.17);
    }else{
      // A soft bowed chord and a slowly spreading upper voice. A muted
      // piano plays a descending response under the starlit second pass.
      if(j===0){
        hit(low,.01,9.8,.033*level,.23,.12);
        hit(mid,.036,9.3,.032*level,.29,.08);
        hit(top,.067,9.2,.029*level,.33,.06);
        hit(top+.034,.091,8.7,.013*level,.41);
      }
      if(j===2||j===4||j===6&&bar%4!==3){
        const key=j===4?mid:(j===2)===answer?top:low;
        hit(key,.012,4,.036*level,.024,.25);
        if(j===4)hit(bass+12,.018,4.75,.026,.032,.16);
      }
    }
    if(j===half-1&&bar%4!==3&&!bridge){
      const tick=(day?.005:.003)*level;
      sweep(bus,at,tick,.72);
      sweep(bus,at+unit*.4,tick*.57,.92);
    }
    if(phrase[j]!=='.'){
      const pitch=scale[parseInt(phrase[j],16)]+12;
      let span=1;
      while(phrase[j+span]==='.')span++;
      const duration=span*(day?1.1:1.18)+(day?.9:1.6);
      const strength=level*(j===0?.057:.047);
      hit(pitch,.014,duration,strength,day?.011:.048,day?.15:.075);
      hit(pitch-12,.028,duration*.93,strength*(answer?.56:.38),day?.026:.067,.13);
      if(day)hit(pitch+19,0,.64,strength*.105,.004);
      else if(span>=3)hit(pitch,unit*1.5,duration*.72,strength*.22,.081,.04);
    }else if(answer&&j===half&&bar%2===0){
      hit(top+12,.016,day?2.25:4.5,.019*level,.021,.13);
    }
  }
  // A rolling thumb line in six, or a softer electric piano in four.
  // Register and left-hand pattern change on the return. The final bar
  // thins the accompaniment to leave the pickup clear.
  function morning(s,bar,j,answer,hit,unit){
    const chord=(answer?s.reprise:s.harmony)[bar], phrase=s.lead[bar];
    const triple=phrase.length===6;
    const level=arc[bar%16]*(bar===31?.72:1);
    if(!j)hit(chord[0],0,triple?5:7,.085,triple?.013:.052,.21);
    if(triple){
      if(j&&bar!==31){
        const index=(answer?'032123':'012321')[j];
        hit(chord[index],.012,3.2,.035*level,.009,.16);
      }
    }else if(j===0||j===5&&bar%4!==3){
      for(let i=1;i<4;i++)hit(chord[i],.017*i,j?3.4:6.9,(j?.015:.028)*level,.028,.12);
      if(j)hit(chord[1]-12,0,3,.051,.029,.19);
    }
    if(phrase[j]==='.'){
      if(answer&&j===phrase.length-2&&bar%2===1)hit(chord[2]+12,.01,2.7,.018*level,.016,.17);
      return;
    }
    let span=1;
    while(phrase[j+span]==='.')span++;
    const pitch=12+scale[parseInt(phrase[j],16)], duration=span*1.12+.8;
    const gain=(j?.044:.056)*level;
    hit(pitch,.012,duration,gain,triple?.007:.031,triple?.21:.063);
    hit(pitch-12,.026,duration*.88,gain*(answer?.51:.34),.026,.11);
    if(triple)hit(pitch+19,0,.52,gain*.09,.004);
    else if(span>2)hit(pitch+12,unit*.98,1.96,gain*.15,.06,.02);
  }
  const bambooReturn=(
    '..6.8. 7..5.. 3...2. ...... 4..6.8 7..5.2 3..... ...... '+
    '.3.56. 5...7. 8..65. 3..... 6..4.3 4...2. 1..... ...... '+
    '6....8 9..7.. 8..6.5 ...... 4..6.. 5.3..2 1..3.4 ....5. '+
    '.3.56. 5...2. 3.5..8 ...... 6..4.3 2....5 1..... ......'
  ).split(' ');
  // During the melody's rests the pianist changes the bass line and
  // lets a broken chord answer. Both arrangements share one running clock.
  const pianoCadences={
    3:chords['Am/G'],7:chords.G7,15:chords['G/B'],19:chords.Am9,27:chords.G6,31:chords.Cmaj7
  };
  function bambooPiano(bar,j,answer,hit,phrase,chord,level){
    const rest=phrase==='......';
    const [bass,low,mid,top]=rest?pianoCadences[bar]||chord:chord;
    if(!j){
      hit(bass,.003,8.7,.058*level,.021,.23);
      if(!rest&&phrase[0]==='.')hit(low,.032,6.8,.024*level,.028,.16);
    }
    if(rest){
      if(j===1)hit(answer?low:top,.018,6.9,.031*level,.024,.13);
      if(j===3)hit(mid,.024,5.5,.024*level,.029,.12);
      if(j===4)hit(answer?top:low,.031,5.2,.019*level,.032,.11);
      return;
    }
    if(j===2&&phrase[j]==='.')hit(mid-12,.014,5.5,.025*level,.022,.18);
    if(j===3){
      hit(low,.009,5.8,.028*level,.022,.15);
      if(phrase[j]==='.')hit(answer?mid:top,.036,5.1,.021*level,.027,.14);
    }
    if(phrase[j]!=='.'){
      let span=1;
      while(phrase[j+span]==='.')span++;
      const gain=span===1?.034:j===0?.05:.044;
      hit(scale[Number(phrase[j])],.017,span+2.35,gain*level,.019,.18);
    }
  }
  function bamboo(s,bar,j,answer,hit,bus,at){
    const chord=(answer?s.reprise:s.harmony)[bar];
    const phrase=(answer?bambooReturn:s.lead)[bar];
    const bridge=bar>=16&&bar<24,breath=bar%4===3;
    const level=(.46+.5*arc[bar%16])*(answer?.94:1)*(bridge?.88:1);
    if(prefs.bambooPiano)return bambooPiano(bar,j,answer,hit,phrase,chord,level);
    const [bass,low,mid,top]=chord;

    // The bass leads a rolled chord. Let the top voice bloom after
    // the hammer, then fall away beneath the right hand.
    if(!j){
      hit(bass,0,8.4,.071*level,.036,.31);
      hit(low,.014,8,.027*level,.028,.18);
      hit(mid,.035,8.8,.021*level,.096,.08);
      hit(top,.066,10.2,.019*level,.274,.04);
      if(!breath&&!bridge)hit(top+.035,.086,9.3,.009*level,.41);
    }
    // A brushed dotted beat and a staggered left hand never double the
    // pickup. The short response changes register on the return.
    if(!breath){
      if(j===(answer?2:3))hit((answer?mid:low)-12,.008,3.7,.033*level,.023,.19);
      if(j===(answer?4:5)&&phrase[j]==='.')hit(answer?top:mid,.02,3.5,.023*level,.017,.14);
      if(j===3&&!bridge&&bar%4!==2)sweep(bus,at+.018,.004*level,.57);
    }else if(phrase==='......'&&bar%8===3){
      if(j===1)hit(answer?mid:top,.022,4.4,.021*level,.028,.13);
      if(j===3)hit(low,.041,4.6,.02*level,.047,.1);
    }
    if(phrase[j]==='.')return;
    let span=1;
    while(phrase[j+span]==='.')span++;
    const pitch=scale[Number(phrase[j])];
    const gain=level*(span===1?.034:span>2?.049:.043);
    // A quiet, slightly stretched bell decays above a warm key. Soften the
    // octave in the bridge and leave the hook's last note ringing longer.
    hit(pitch,.009,span+2.55,gain,.018,.17);
    hit(pitch+12,.015,span+1.45,gain*(bridge?.24:answer?.36:.49),.024,.04);
    if(!bridge&&span>=2&&bar%4===0)hit(pitch+19.002,.012,1.18,gain*.115,.008);
  }
  function seafoam(s,bar,j,answer,hit,bus,at){
    const [bass,low,mid,top]=(answer?s.reprise:s.harmony)[bar];
    const phrase=s.lead[bar],bridge=bar>=16&&bar<24,rest=bar%8===7;
    const level=(.5+.5*arc[bar%16])*(bridge?.87:1);
    // Thumb bass and staggered electric piano. Let the eighth bar breathe.
    if(j===0){
      hit(bass,0,7.8,.082*level,.021,.24);
      hit(low,.012,7.4,.027*level,.019,.15);
      hit(mid,.024,7.1,.024*level,.021,.14);
      hit(top,.04,6.9,.022*level,.023,.13);
    }
    if(j===(answer?3:5)){
      if(!rest)hit(bass+12,.004,2.9,.032*level,.016,.17);
      hit(answer?low+12:mid,.024,3.6,.023*level,.012,.16);
    }
    // The brushes drop out under the bridge's longer, softer notes.
    if(!bridge&&!rest&&(j===2||j===6))sweep(bus,at+.015,(j===2?.008:.005)*level,.71);
    if(answer&&!rest&&j===6&&phrase[j]==='.')hit(top+12,.022,2.3,.016*level,.012,.09);
    if(phrase[j]==='.')return;
    let span=1;
    while(phrase[j+span]==='.')span++;
    const pitch=scale[parseInt(phrase[j],16)],gain=(span===1?.036:.05)*level;
    // A very short upper partial gives the rounded mallet its initial tap.
    hit(pitch,.009,span+2.6,gain,.012,.16);
    hit(pitch+12,.012,span+1.4,gain*(bridge?.26:.46),.008,.06);
    if(span>1&&!bridge)hit(pitch+19,.008,.85,gain*.12,.004);
  }
  // Soft felt keys over a slowly opening bass. Keep the second dotted beat
  // clear for a single high reflection when the tune leaves space.
  function firefly(s,bar,j,answer,hit){
    const [bass,low,mid,top]=(answer?s.reprise:s.harmony)[bar];
    const line=s.lead[bar], bridge=bar>=16&&bar<24;
    const level=(.55+.42*arc[bar%16])*(bridge?.87:1);
    if(j===0){
      hit(bass,0,8.7,.057*level,.083,.12);
      hit(low,.026,8.1,.019*level,.131,.035);
      hit(answer?top:mid,.077,7.4,.016*level,.207,.04);
    }
    if(j===3){
      const note=answer?mid:top;
      hit(note,.011,5.7,.019*level,.083,.06);
      if(line[j]==='.'&&!bridge&&bar%4!==3){
        hit(note+12,.022,3.1,.012*level,.035,.04);
        hit(note+24,.024,1.3,.002*level,.026);
      }
    }
    if(answer&&j===4&&bar%4===1)hit(bass+12,.031,3.9,.017*level,.038,.12);
    if(line[j]==='.')return;
    let span=1;
    while(line[j+span]==='.')span++;
    const pitch=scale[parseInt(line[j],16)], gain=level*(span===1?.021:.032);
    hit(pitch,.014,span+2.2,gain,.028,.087);
    hit(pitch+12,.019,span+1.2,gain*(bridge?.18:.33),.062,.025);
  }
  function windbell(s,bar,j,answer,hit){
    const [bass,low,mid,top]=(answer?s.reprise:s.harmony)[bar];
    const line=s.lead[bar], bridge=bar>=16&&bar<24;
    const level=(.53+.48*arc[bar%16])*(bridge?.88:1);
    if(j===0){
      hit(bass,0,10.2,.06*level,.084,.11);
      hit(low,.013,9,.021*level,.16,.03);
      hit(mid,.046,8.6,.018*level,.34);
    }
    // Thumb and fingers trade places on the return. Leave a beat of air
    // before each new phrase, keeping the sustained chord underneath.
    if(j===0||j===3||j===5){
      const pluck=j===0?low:j===3?top:mid;
      const octave=answer?j===3:j===5;
      const gain=level*(line[j]==='.'?.022:.013);
      hit(pluck+(octave?12:0),.021,4.6,gain,.012,.23);
    }
    if(j===6&&bar%4===3&&line[j]==='.')hit(top,.03,3,.015*level,.033,.1);
    if(line[j]==='.')return;
    let span=1;
    while(line[j+span]==='.')span++;
    const pitch=scale[parseInt(line[j],16)],gain=level*(span===1?.021:.031);
    // The off-harmonic glass partial rings very briefly above the soft core.
    hit(pitch,.006,span+2.8,gain,.024,.087);
    hit(pitch+12,.012,span+1.1,gain*(answer?.43:.32),.016,.04);
    hit(pitch+19.14,.009,1.1,gain*(bridge?.07:.13),.009);
  }
  function harbor(s,bar,j,answer,hit,bus,at){
    const [bass,low,mid,top]=(answer?s.reprise:s.harmony)[bar];
    const line=s.lead[bar],bridge=bar>=16&&bar<24;
    const rest=bar%4===3,level=(.56+.45*arc[bar%16])*(bridge?.86:1);
    if(!j){
      hit(bass,0,9.1,.073*level,.028,.22);
      hit(low,.015,8.6,.022*level,.057,.1);
      hit(mid,.044,9.2,.018*level,.188,.052);
      hit(top,.076,9.8,.018*level,.271,.035);
    }
    // An offbeat piano dyad answers the melody. The brushes and bass
    // pickup drop out at the cadence and through the central eight bars.
    if(j===(answer?5:3)&&line[j]==='.'){
      hit(answer?mid:low,.013,4.6,.027*level,.014,.22);
      hit(top,.035,4.4,.019*level,.021,.14);
    }
    if(!bridge&&!rest){
      if(j===5)hit(bass+12,.01,3.1,.032*level,.021,.16);
      if(j===2||j===6)sweep(bus,at+.009,(j===2?.005:.003)*level,.65);
    }
    if(line[j]==='.'){
      if(answer&&j===2&&rest)hit(mid+12,.023,3.3,.014*level,.051,.08);
      return;
    }
    let span=1;
    while(line[j+span]==='.')span++;
    const pitch=scale[Number(line[j])],gain=level*(span===1?.032:.044);
    hit(pitch,.012,span+2.4,gain,.018,.14);
    hit(pitch+12,.017,span+1.2,gain*(answer?.52:.38),.025,.05);
    if(span>=3&&!bridge)hit(pitch+19.04,.014,1.16,gain*.103,.012);
  }
  // Window Seat. A soft kick on one and the "and" of three, a brushed rim on
  // two and four and a muted bass under staggered electric piano. Felt keys
  // carry the tune. On the return, long notes leave a quiet tape echo. The
  // bridge drops the kick so the chords can breathe.
  function lofi(s,bar,j,answer,hit,unit,bus,at){
    const [bass,low,mid,top]=(answer?s.reprise:s.harmony)[bar];
    const line=s.lead[bar],bridge=bar>=16&&bar<24,turn=bar%8===7;
    const level=(.55+.45*arc[bar%16])*(bridge?.86:1);
    if(!bridge){
      if(j===0||j===5&&!turn)tone(bus,-20,at,.13,(j?.026:.036)*level,.002,0,'sine',12);
      if(turn&&j===7)tone(bus,-20,at,.1,.017*level,.002,0,'sine',10);
    }
    if(j===2||j===6){
      sweep(bus,at+.004,(bridge?.006:.012)*level,.62);
      if(!bridge)tone(bus,-5,at,.05,.008*level,.001,0,'triangle',9);
    }
    if(j%2&&!(bridge&&j===7))sweep(bus,at,(bridge?.0018:.0032)*level,1.55);
    if(!j){
      hit(bass,0,bridge?7.4:2.7,.074*level,.012,.21);
      hit(low,.012,7.2,.025*level,.018,.2);
      hit(mid,.03,7,.022*level,.02,.17);
      hit(top,.05,6.8,.02*level,.022,.15);
    }
    if(!bridge){
      if(j===3)hit(bass+12,.006,.9,.026*level,.01,.18);
      if(j===6&&!turn)hit(bass+(bass>=-16?-5:7),.01,1.5,.05*level,.012,.2);
    }
    // Re-strike the upper chord in the gaps, on a different beat each pass.
    if(j===(answer?3:4)&&line[j]==='.'&&!turn){
      hit(mid,.01,2.4,.014*level,.01,.18);
      hit(top,.026,2.2,.012*level,.012,.15);
    }
    if(line[j]==='.')return;
    let span=1;
    while(line[j+span]==='.')span++;
    const pitch=scale[parseInt(line[j],16)],gain=level*(span===1?.041:.055);
    hit(pitch,.012,span+2.2,gain,.02,.12);
    hit(pitch+12,.018,span+.9,gain*(answer?.5:.42),.03,.03);
    if(answer&&span>=3&&!turn)hit(pitch,unit*1.5,span+1,gain*.22,.03,.05);
  }
  function beat(b){
    const {score:s,step,bus}=b;
    const unit=30/s.bpm,n=s.lead[0].length,j=step%n;
    const bar=Math.floor(step/n)%s.lead.length,answer=step>=s.lead.length*n;
    const at=b.next+(j%2?unit*s.swing:0),chord=s.harmony[bar],style=s.style;
    const dance=style==='pop'||style==='pulse',float=style==='cloud'||style==='harp';
    const hit=(pitch,time,duration,peak,attack,shine=0)=>tone(bus,s.key+pitch,at+time,duration*unit,peak,attack,shine);
    if(style==='harbor'||style==='wood'||style==='morning'||style==='seafoam'||style==='firefly'||style==='windbell'){
      if(style==='harbor')harbor(s,bar,j,answer,hit,bus,at);
      else if(style==='windbell')windbell(s,bar,j,answer,hit);
      else if(style==='firefly')firefly(s,bar,j,answer,hit);
      else if(style==='seafoam')seafoam(s,bar,j,answer,hit,bus,at);
      else if(style==='wood')bamboo(s,bar,j,answer,hit,bus,at);
      else morning(s,bar,j,answer,hit,unit);
      b.next+=unit;b.step=(step+1)%(2*s.lead.length*n);return;
    }
    if(style==='lofi'){
      lofi(s,bar,j,answer,hit,unit,bus,at);
      b.next+=unit;b.step=(step+1)%(2*s.lead.length*n);return;
    }
    if(style==='spring'||style==='lantern'){
      railway(s,bar,j,answer,hit,unit,bus,at);
      b.next+=unit;b.step=(step+1)%(2*s.lead.length*n);return;
    }
    if(style==='patio'||style==='lunar'||style==='relay'||style==='amber'){
      quartet(s,bar,j,answer,hit,unit,bus,at);
      b.next+=unit;b.step=(step+1)%(2*s.lead.length*n);return;
    }
    if(style==='pearl'){
      waltz(s,bar,j,answer,hit,unit);
      b.next+=unit;b.step=(step+1)%(2*s.lead.length*n);return;
    }
    // Rounded upright bass, with a soft fifth before the next downbeat.
    if(j===0||j===(n===6?4:5)||dance&&j===3){
      const base=chord[0];
      hit(base+(j?(base>=-16?-5:7):0),0,j?2.35:3.55,j?.064:.105,.014,.18);
    }
    // Humanised comping: stagger the tines and alternate inversions.
    const pattern=n===6?'..x.x.':float?'x....x..':dance?'.x.x..x.':bar%2?'..x..x..':'x..x..x.';
    if(pattern[j]==='x'){
      for(let k=1;k<=3;k++){
        const note=chord[k]+(answer&&k===1&&bar%2?12:0);
        hit(note,k*.009,float?4.8:j?2.15:3.2,float?.021:.026,float?.055:.009,.13);
      }
    }
    const degree=s.lead[bar][j];
    if(degree!=='.'){
      const note=scale[parseInt(degree,16)]+(style==='keys'?0:12);
      const length=float?4.3:dance?2.2:3.25;
      // Body, rapidly decaying wooden partial, then occasional celesta answers.
      hit(note,.005,length,j?.049:.057,float?.033:.008,.19);
      hit(note+24,.005,.44,.006,.003);
      if((answer||float||style==='waltz')&&j===0)
        hit(note-12,.022,length*.92,.024,.019,.12);
      if(j===n-3&&bar%2===0)hit(note,.9*unit,1.85,.015,.015,.2);
    }else if((style==='harp'||answer)&&j%2){
      hit(chord[1+(j+bar)%3]+12,.012,2.4,.014,.008,.13);
    }
    if(!float){
      if(j%2||j===2)sweep(bus,at,j===2||j===6?.011:.004);
      if(j===0||dance&&j===4)hit(-26,0,.47,.054,.003);
      if(j===2||n===8&&j===6)hit(7,.006,.16,.015,.002,.23);
    }
    b.next+=unit;
    b.step=(step+1)%(2*s.lead.length*n);
  }
  // Ambience. An optional generated bed under the music: rain on glass, a
  // slow shoreline or a quiet hearth. One seeded stereo noise loop, two
  // filters and sparse seeded details on the audio clock. No recordings.
  // It stops whenever Cartigan is paused or hidden and follows the sleep timer.
  const ambiences=Object.freeze(['Off','Rain','Shore','Hearth']);
  const wantsAir=()=>prefs.ambience!=='Off'&&prefs.ambienceVolume>0;
  let air=null,airTimer=null,grain=null,airSeed=1;
  function chance(){
    airSeed=Math.imul(1664525,airSeed)+1013904223|0;
    return (airSeed>>>0)/4294967296;
  }
  function texture(){
    if(grain)return grain;
    const rate=ctx.sampleRate,length=Math.floor(rate*6.7),seam=Math.floor(rate*.12);
    grain=ctx.createBuffer(2,length,rate);
    for(let c=0;c<2;c++){
      const data=grain.getChannelData(c);
      let seed=2903+c*7919,b0=0,b1=0,b2=0,high=1e-9;
      for(let i=0;i<length;i++){
        seed=Math.imul(1664525,seed)+1013904223|0;
        const white=seed/2147483648;
        // Paul Kellet's economy pink-noise filter. Each side has its own seed.
        b0=.99765*b0+white*.099046;
        b1=.963*b1+white*.2965164;
        b2=.57*b2+white*1.0526913;
        data[i]=b0+b1+b2+white*.1848;
      }
      // Fold the tail into the head at equal power. The loop ends where the
      // fold began, so the wrap joins two neighbouring samples.
      for(let i=0;i<seam;i++){
        const w=i/seam;
        data[i]=data[i]*Math.sqrt(w)+data[length-seam+i]*Math.sqrt(1-w);
      }
      for(let i=0;i<length-seam;i++)high=Math.max(high,Math.abs(data[i]));
      for(let i=0;i<length;i++)data[i]/=high;
    }
    grain.loopAt=(length-seam)/rate;
    return grain;
  }
  // High-pass and low-pass corners in Hz, then the bed level.
  const airShapes={Rain:[420,6800,.08],Shore:[80,520,.13],Hearth:[70,380,.085]};
  function airLevel(now=ctx.currentTime){
    if(!air)return;
    const fade=deadline?Math.min(1,Math.max(0,(deadline-Date.now())/15000)):1;
    air.out.gain.setTargetAtTime(prefs.ambienceVolume/100*fade*fade,now,deadline?.09:.15);
  }
  function breathe(){
    const live=mix&&ctx.state==='running'&&!blocked()&&wantsAir()&&airShapes[prefs.ambience]&&
      ctx.createBuffer&&ctx.createBufferSource&&ctx.createBiquadFilter;
    if(!live)return hush();
    if(air?.name===prefs.ambience)return airLevel();
    hush();
    const name=prefs.ambience,[hp,lp,bedLevel]=airShapes[name],now=ctx.currentTime;
    const out=ctx.createGain(),bed=ctx.createGain(),src=ctx.createBufferSource();
    const high=ctx.createBiquadFilter(),low=ctx.createBiquadFilter();
    out.gain.setValueAtTime(0,now);
    bed.gain.value=name==='Shore'?bedLevel*.3:bedLevel;
    high.type='highpass';high.frequency.value=hp;high.Q.value=.6;
    low.type='lowpass';low.frequency.value=lp;low.Q.value=.5;
    src.buffer=texture();src.loop=true;src.loopEnd=grain.loopAt;
    src.connect(high).connect(low).connect(bed).connect(out);
    out.connect(mix);
    // Fixed positions for droplets and embers. Older hosts keep them centred.
    const spots=ctx.createStereoPanner?[-.72,-.28,.18,.66].map(pan=>{
      const side=ctx.createStereoPanner();
      side.pan.value=pan;side.connect(out);return side;
    }):[out];
    src.start(now);
    air={name,out,bed,low,src,spots,next:now+.4};
    airLevel(now);
    drift();
    airTimer=setInterval(drift,110);
  }
  function hush(immediate=false){
    if(airTimer!=null){clearInterval(airTimer);airTimer=null;}
    if(!air)return;
    const {out,src}=air;
    air=null;
    if(immediate||ctx.state!=='running'){
      try{src.stop();}catch(_){}
      return out.disconnect();
    }
    const now=ctx.currentTime;
    out.gain.setTargetAtTime(0,now,.08);
    try{src.stop(now+.5);}catch(_){}
    setTimeout(()=>out.disconnect(),540);
  }
  // Rain: small rising plinks and the odd splash. Shore: one wave at a time,
  // opening the filter on the crest. Hearth: embers and a slow flicker.
  function drift(){
    if(!air)return;
    const now=ctx.currentTime,end=now+.25;
    if(air.next<now)air.next=now+.02;
    while(air.next<end){
      const at=air.next,spot=air.spots[Math.floor(chance()*air.spots.length)];
      if(air.name==='Rain'){
        tone(spot,25+Math.floor(chance()*13),at,.024+chance()*.05,.005+chance()*.014,.0015,0,'sine',-(4+chance()*8));
        if(chance()<.18)sweep(spot,at+.004,.0025+chance()*.005,1.5+chance()*.9);
        air.next+=.035+chance()*.15;
      }else if(air.name==='Shore'){
        const rise=2.1+chance()*1.7,fall=3.6+chance()*2.8,crest=.75+chance()*.25;
        air.bed.gain.setTargetAtTime(airShapes.Shore[2]*crest,at,rise/3);
        air.bed.gain.setTargetAtTime(airShapes.Shore[2]*.28,at+rise,fall/3);
        air.low.frequency.setTargetAtTime(900+chance()*800,at,rise/3);
        air.low.frequency.setTargetAtTime(430,at+rise,fall/3);
        for(let k=0;k<7;k++){
          const side=air.spots[Math.floor(chance()*air.spots.length)];
          sweep(side,at+rise*.8+k*(.12+chance()*.16),.0035*crest,.48+chance()*.2);
        }
        air.next+=rise+fall+chance()*1.2;
      }else{
        sweep(spot,at,.005+chance()**3*.04,1.05+chance()*1.4);
        if(chance()<.2)for(let k=1;k<=1+Math.floor(chance()*3);k++)
          sweep(spot,at+k*(.012+chance()*.03),.003+chance()*.012,1.4+chance()*.9);
        if(chance()<.3)air.bed.gain.setTargetAtTime(airShapes.Hearth[2]*(.72+chance()*.28),at,.35);
        air.next+=.07+chance()*.55;
      }
    }
  }
  // Read the wall clock from the existing music scheduler. Hidden or paused
  // sessions have no timer to wake them. Check expiry before restarting a score.
  let deadline=0, seconds=0, changed=null;
  const sleepLeft=()=>seconds;
  function musicLevel(){
    const fade=deadline?Math.min(1,Math.max(0,(deadline-Date.now())/15000)):1;
    const volume=prefs.music?prefs.musicVolume/100:0;
    musicBus.gain.setTargetAtTime(volume*fade*fade,ctx.currentTime,deadline ? .09 : .026);
    airLevel();
  }
  function sleep(minutes,notify){
    if(!Number.isInteger(minutes)||minutes<0||minutes>90)return;
    deadline=minutes?Date.now()+minutes*60000:0;
    seconds=minutes*60;
    changed=minutes?notify:null;
    if(mix)musicLevel();
  }
  function checkSleep(){
    if(!deadline)return true;
    const left=Math.max(0,Math.ceil((deadline-Date.now())/1000));
    if(!left){
      const notify=changed;
      prefs.music=false;
      prefs.ambience='Off';
      hush();
      sleep(0);
      stop(true);
      notify?.(0);
      return false;
    }
    if(left<=15)musicLevel();
    if(left!==seconds){
      seconds=left;
      changed?.(left);
    }
    return true;
  }
  function schedule(){
    if(!checkSleep())return;
    const now=ctx.currentTime;
    beds=beds.filter(b=>{
      if(b.end<=now){b.bus.disconnect();return false;}
      if(b.next<now)b.next=now+.018;
      while(b.next<Math.min(now+.23,b.end))beat(b);
      return true;
    });
    if(!beds.length){clearInterval(timer);timer=null;}
  }
  // Remember the scheduled envelope. Some Android WebViews do not offer
  // cancelAndHoldAtTime, and gain.value alone can be a render quantum behind.
  function amplitude(b,at){
    const u=Math.max(0,Math.min(1,(at-b.start)/b.fade));
    // Reconstruct the same piecewise-linear curve Web Audio receives.
    const i=Math.floor(u*b.curve.length);
    if(i===b.curve.length)return b.to;
    const left=i?b.curve[i-1]:b.from;
    return left+(b.curve[i]-left)*(u*b.curve.length-i);
  }
  function hold(b,now){
    const p=b.bus.gain,level=amplitude(b,now);
    if(typeof p.cancelAndHoldAtTime==='function')p.cancelAndHoldAtTime(now);
    else p.cancelScheduledValues(now);
    // Some WebViews accept cancelAndHoldAtTime but jump at the next ramp
    // after an interrupted crossfade. Pin the splice to the scheduled gain.
    p.setValueAtTime(level,now);
    return level;
  }
  // A short sine/cosine pair keeps unrelated songs near constant power
  // at the midpoint. Segmented ramps also support interruption mid-curve.
  function envelope(b,from,to,now,duration,blend=true){
    const curve=[],count=blend?16:1;
    for(let i=1;i<=count;i++){
      const angle=Math.PI*.5*i/count;
      const level=i===count?to:Math.hypot(from*Math.cos(angle),to*Math.sin(angle));
      curve.push(level);
      b.bus.gain.linearRampToValueAtTime(level,now+duration*i/count);
    }
    Object.assign(b,{start:now,fade:duration,from,to,curve});
  }
  function fadeTo(b,to,now,duration,blend=true){
    envelope(b,hold(b,now),to,now,duration,blend);
  }
  const releases=new Set();
  function release(b,duration){
    const now=ctx.currentTime;
    if(amplitude(b,now)===0)return b.bus.disconnect();
    fadeTo(b,0,now,duration,false);
    const item={bus:b.bus};
    releases.add(item);
    item.timer=setTimeout(()=>{
      if(releases.delete(item))item.bus.disconnect();
    },duration*1000+35);
  }
  function stop(immediate=false){
    clearInterval(timer);timer=null;
    // A paused context can freeze a release in mid-ramp. Remove those
    // tails too, even if the foreground already switched music off.
    if(immediate||ctx?.state!=='running'){
      for(const item of releases){
        clearTimeout(item.timer);
        item.bus.disconnect();
      }
      releases.clear();
    }
    for(const b of beds){
      const {bus}=b;
      if(immediate||ctx.state!=='running')bus.disconnect();
      else release(b,.055);
    }
    beds=[];
  }
  function sync(){
    breathe();
    if(!mix||ctx.state!=='running'||blocked()||!prefs.music||!prefs.musicVolume)return stop(blocked());
    if(!checkSleep())return;
    const name=selected();
    let prev=beds[beds.length-1];
    if(prev?.name===name)return;
    // Crossfade the outgoing phrase while it continues to play. Keep two scores at most.
    const now=ctx.currentTime;
    // Going back during a transition should resume the same phrase, not
    // double its opening downbeat. Reuse both playheads and reverse the mix.
    const back=beds[0];
    if(back?.name===name&&back.end>now){
      const duration=Math.max(.21,Math.min(.85,now-prev.start));
      prev.end=now+duration;
      back.end=Infinity;
      fadeTo(prev,0,now,duration);
      fadeTo(back,1,now,duration);
      beds.reverse();
      schedule();
      return;
    }
    // During a quick third selection let the louder phrase carry the mix.
    // The quieter phrase plays out only its existing notes for 35 ms.
    if(beds.length>1){
      const quieter=amplitude(beds[0],now)<=amplitude(prev,now)?0:1;
      release(beds.splice(quieter,1)[0],.035);
      prev=beds[0];
    }
    if(prev){
      prev.end=now+.85;
      fadeTo(prev,0,now,.85);
    }
    const bus=ctx.createGain(),fade=prev ? .85 : .28;
    bus.gain.setValueAtTime(0,now);
    const incoming={name,bus,score:scores[name],next:now+.025,step:0,end:Infinity};
    envelope(incoming,0,1,now,fade,!!prev);
    bus.connect(musicBus);
    beds.push(incoming);
    schedule();
    if(timer==null)timer=setInterval(schedule,110);
  }
  function levels(){
    tune();
    musicLevel();
    fxBus.gain.setTargetAtTime(prefs.sfx?prefs.sfxVolume/100:0,ctx.currentTime,.014);
  }
  function unlock(){
    if(blocked() || (!prefs.music&&!prefs.sfx&&!wantsAir()))return;
    try{
      if(!ctx)ctx=new AudioContext({latencyHint:'interactive'});
      if(!mix){
        musicBus=ctx.createGain();fxBus=ctx.createGain();
        musicBus.gain.value=fxBus.gain.value=0;
        equalizer();
        room();levels();ctx.onstatechange=sync;
      }
      if(ctx.state==='running')sync();
      else if(!pending){
        const request=pending=ctx.resume();
        request.then(sync,()=>{}).finally(()=>{if(pending===request)pending=false;});
      }
    }catch(_){/* Keep navigation and haptics working without Web Audio. */}
  }
  // A new input releases only the pending folder cue. Music and other effects
  // keep their own envelopes, even when Back interrupts an opening.
  let pocketBus, latch;
  // Android's one-shot bridge controls duration only. All multipliers are
  // fractions of the master setting. Sound instruments are independent.
  const pulseGroups=Object.freeze({
    navigation:['move','browse','page','bank'],
    menu:['open','quickOpen','back'],
    folders:['folder','unfold','fold'],
    launch:['launch','seat'],
    rewards:['favorite','journal','stamp'],
    alerts:['error','boot']
  });
  const pulseByCue=Object.fromEntries(Object.entries(pulseGroups)
    .flatMap(([group,cues])=>cues.map(cue=>[cue,group])));
  const pulseOptions=Object.freeze(['Off','Short','Medium','Original']);
  function pulseLevel(group,levels=prefs.pulseLevels){
    const value=levels?.[group];
    return pulseOptions.includes(value)?value:'Original';
  }
  function buzz(ms,level){
    const step=pulseOptions.indexOf(level);
    if(step<1||!prefs.haptics||!prefs.vibration||blocked()||!window.Thor?.buzz)return false;
    const duration=Math.max(1,Math.round(ms*prefs.vibration/60*(step/3)));
    try {window.Thor.buzz(duration);return true;} catch {return false;}
  }
  function samplePulse(group,level){
    if(!Object.prototype.hasOwnProperty.call(pulseGroups,group))return false;
    cancelFolder();
    return buzz(pulses[pulseGroups[group][0]],level);
  }
  function cancelLatch(){
    if(latch)clearTimeout(latch.timer);
    latch=null;
  }
  // These contacts line up with the 6 ms audio lead plus the impact notes.
  // Drop a callback if a reversal took ownership or a busy WebView missed it.
  function scheduleLatch(delay,duration){
    const contact={due:performance.now()+delay,level:pulseLevel('folders')};
    latch=contact;
    contact.timer=setTimeout(()=>{
      if(latch!==contact)return;
      latch=null;
      if(!reduced?.matches&&performance.now()<=contact.due+60){
        buzz(duration,pulseLevel('folders'));
      }
    },delay);
  }
  function releasePocket(){
    if(!pocketBus)return;
    pocketBus.gain.setTargetAtTime(0,ctx.currentTime,.005);
    pocketBus=null;
  }
  function cancelFolder(){
    cancelLatch();
    releasePocket();
  }
  // Keep each gesture's melodic contour. Revoice it with a different instrument.
  const instruments = Object.freeze(['Original', 'Felt', 'Porcelain', 'Marimba', 'Silent']);
  const cueGroups = {
    browse:'selection', move:'selection', page:'page', bank:'page',
    folder:'folder', unfold:'folder', fold:'close', launch:'launch', seat:'launch',
    open:'menu', back:'menu', quickOpen:'menu'
  };
  function instrument(group, choices=prefs.cueStyles){
    const value=choices?.[group];
    return instruments.includes(value)?value:'Original';
  }
  function strike(bus, note, at, length, peak, style){
    if(style==='Felt'){
      tone(bus,note-12,at,length*.9,peak*.81,.012,.02);
    }else if(style==='Porcelain'){
      tone(bus,note,at,length*1.16,peak*.74,.004,.22);
      tone(bus,note+19,at+.008,length*.55,peak*.13,.005,0);
    }else{
      tone(bus,note-12,at,length*.75,peak*.88,.003,.16,'triangle',3);
      tone(bus,note+12,at,length*.32,peak*.13,.002,0);
    }
  }
  function play(name,group=cueGroups[name],preview=''){
    const style=instruments.includes(preview)?preview:instrument(group);
    if(blocked()||!Object.prototype.hasOwnProperty.call(cues,name))return;
    cancelFolder();
    // Resolve before reduced motion substitutes the shorter folder sound.
    const tactile=pulseLevel(pulseByCue[name]);
    const pocket=name==='unfold'||name==='fold';
    if(pocket&&reduced?.matches)name=name==='unfold'?'open':'back';
    let strength=1;
    if(!preview&&(name==='move'||name==='browse')){
      const now=performance.now(),gap=now-lastMove;
      if(gap<50)return;
      // Keep the initial tap clear, then soften the tail of a held direction.
      strength=.63+.37*Math.min(1,(gap-50)/160);
      lastMove=now;
    }
    if(buzz(pulses[name]*strength,tactile)){
      if(name==='fold')scheduleLatch(211,12);
      if(name==='unfold'&&tactile==='Original')scheduleLatch(280,6);
    }
    if(!prefs.sfx||!prefs.sfxVolume||style==='Silent')return;
    unlock();
    if(!ctx||(ctx.state!=='running'&&!window.navigator?.userActivation?.isActive))return;
    const at=ctx.currentTime+.006,s=scores[selected()];
    let bus=fxBus;
    if(pocket||name==='folder'){
      bus=pocketBus=ctx.createGain();
      bus.connect(fxBus);
      if(style==='Original'&&name==='unfold')sweep(bus,at+.047,.005,.73);
      if(style==='Original'&&name==='fold')sweep(bus,at+.15,.004,.94);
    }
    // Reduced motion skips the slide, preserving just the brief confirmation.
    const still=reduced?.matches;
    // Paper brushing past the spine, then the low click of a rubber stamp.
    if(name==='journal')sweep(fxBus,at+.011,.011,.71);
    if(name==='stamp'){
      tone(fxBus,-17,at,.079,.082,.002,.21,'sine',13);
      sweep(fxBus,at+.004,.018,1.48);
    }
    if(!still&&style==='Original'){
      if(name==='folder')sweep(bus,at+.015,.005,.74);
      if(name==='page'||name==='launch')sweep(fxBus,at+.007,name==='page'?.008:.018);
      if(name==='launch'||name==='seat'){
        tone(fxBus,-15,at,.074,.063,.002,.19,'sine',16);
        sweep(fxBus,at+.019,.014);
      }
    }
    const phrase=still&&name==='launch'?'open':name;
    for(const [key,delay,duration,gain,attack=.005,shine=s.shine,drop=0] of cues[phrase]){
      const note=key+12+s.key;
      if(style==='Original')tone(bus,note,at+delay,duration,gain*strength,attack,shine,'sine',drop);
      else strike(bus,note,at+delay,duration,gain*strength,style);
    }
  }
  function configure(options={},pause=false){
    if(deadline&&!pause&&(options.music===false||options.musicVolume===0))sleep(0);
    for(const key of Object.keys(prefs)){
      if(!Object.prototype.hasOwnProperty.call(options,key))continue;
      const v=options[key];
      if(typeof prefs[key]==='number'){
        if(Number.isFinite(v))prefs[key]=Math.max(0,Math.min(100,Math.round(v)));
      }else if(typeof v===typeof prefs[key])prefs[key]=v;
    }
    if(!ambiences.includes(prefs.ambience))prefs.ambience='Off';
    // A quick mute followed by unmute must not bring back the old impact.
    if(!prefs.sfx||!prefs.sfxVolume)releasePocket();
    if(latch&&(!prefs.haptics||!prefs.vibration||pulseLevel('folders')!==latch.level))cancelLatch();
    if(mix)levels();
    // Android can restore music after visibility changes while effects are muted.
    // A suspended context needs resume() before the scheduler can start again.
    if((prefs.music&&prefs.musicVolume||wantsAir())&&(!mix||ctx.state==='suspended'))unlock();
    else sync();
  }
  function reconcile(){
    if(!blocked()){
      if(ctx||(prefs.music&&prefs.musicVolume)||wantsAir())unlock();
      return;
    }
    cancelFolder();
    stop(true);
    hush(true);
    if(!mix)return;
    // Break the old output path before suspension. Scheduled DSP test tones,
    // folder cues and delay tails must never play through a later unlock.
    (filters[filters.length-1]||mix).disconnect();
    mix=musicBus=fxBus=null;
    filters=[];pending=false;lastSample=lastMove=-Infinity;
    ctx.suspend().then(()=>{
      // A rapid return can beat completion of the platform suspend request.
      if(!blocked()&&ctx.state==='suspended')unlock();
    },()=>{});
  }
  function setPaused(value){
    if(nativePaused===!!value)return;
    nativePaused=!!value;
    reconcile();
  }
  reduced?.addEventListener?.('change',cancelFolder);
  document.addEventListener('visibilitychange',reconcile);
  window.Sound=Object.freeze({setPaused,pulseOptions,pulseLevel,samplePulse,tracks,ambiences,sleep,sleepLeft,instruments,instrument,unlock,play,cancelFolder,configure,frequencies,bands,sample,setDSP,getDSP:()=>profile,nowPlaying:selected});
})();
