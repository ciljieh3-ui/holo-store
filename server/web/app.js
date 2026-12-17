function ico(n,c){return '<svg class="ico'+(c?' '+c:'')+'" aria-hidden="true"><use href="#i-'+n+'"/></svg>';}
var SUPABASE_URL='https://xmgmztkonjykriecsngn.supabase.co';
var SUPABASE_PUBLISHABLE_KEY='sb_publishable_9bmBGnVlKB4CD__t5P6GNA_NRfWNPS1';
var supabaseClient=null;
var supabaseUser=null;
var supabaseReady=false;
var supabaseSdkPromise=null;
function loadSupabaseSdk(){
  if(window.supabase&&window.supabase.createClient)return Promise.resolve(window.supabase);
  if(!supabaseSdkPromise){
    supabaseSdkPromise=new Promise(function(resolve,reject){
      var s=document.createElement('script');
      s.src='https://cdn.jsdelivr.net/npm/@supabase/supabase-js@2';
      s.async=true;
      s.onload=function(){resolve(window.supabase);};
      s.onerror=function(){supabaseSdkPromise=null;reject(new Error('Supabase SDK tidak termuat. Periksa koneksi internet.'));};
      document.head.appendChild(s);
    });
  }
  return supabaseSdkPromise;
}
async function initSupabaseAuth(){
  await loadSupabaseSdk();
  if(!window.supabase||!window.supabase.createClient)throw new Error('Supabase SDK tidak termuat. Periksa koneksi internet.');
  if(!supabaseClient){
    supabaseClient=window.supabase.createClient(SUPABASE_URL,SUPABASE_PUBLISHABLE_KEY,{auth:{persistSession:true,autoRefreshToken:true,detectSessionInUrl:true}});
    supabaseClient.auth.onAuthStateChange(function(event,session){
      setTimeout(function(){
        if(event==='SIGNED_OUT'){supabaseUser=null;supabaseReady=false;userName='';return;}
        if(session&&session.user&&!session.user.is_anonymous)applyCustomerSession(session.user);
      },0);
    });
  }
  var result=await supabaseClient.auth.getSession();
  var session=result&&result.data?result.data.session:null;
  if(session&&session.user&&session.user.is_anonymous){
    await supabaseClient.auth.signOut({scope:'local'});
    session=null;
  }
  if(session&&session.user)applyCustomerSession(session.user);
  else{supabaseUser=null;supabaseReady=false;}
  try{await initProducts();}catch(productErr){console.error(productErr);}
  return session;
}
var chatThread=null,chatChannel=null,chatMessages=[],chatUnread=0,chatInitPromise=null;
var TELEGRAM_ADMIN_USERNAME='ciljiehxit';
var REFERRAL_DISCOUNT=5000;
var REFERRAL_REWARD=1000;
var DEFAULT_MUSIC_PLAYLIST=[{title:'Sempurna',artist:'Ciljieh',icon:'',cover:'https://cdn.phototourl.com/member/2026-10-03-3c0aa820-2d15-4839-a46a-e7f467fc635a.jpg',src:'https://www.image2url.com/r2/default/audio/1791067239055-f82421e2-06eb-4c48-a2aa-7be1e69706e5.mp3'},{title:'J.A.P',artist:'Sheila On 7',icon:'',cover:'https://cdn.phototourl.com/member/2026-10-03-c4e3f77f-3a7a-4928-ae58-17616462cf3f.jpg',src:'https://www.image2url.com/r2/default/audio/1791067912051-0b37e52b-b7dc-4cd9-896a-02b3a89b1f64.mp3'}];
var MUSIC_PLAYLIST=DEFAULT_MUSIC_PLAYLIST.slice();
var tgFileUrlCache={};
var products={};
var DEFAULT_PRODUCTS={senjata:{name:'Hologram Senjata',icon:'',tag:'Premium',price:'20.000',priceNum:20000,desc:'Tampilan hologram untuk elemen visual senjata.',features:['Pilihan tampilan hologram','Detail visual bergaya futuristik','Informasi produk tersedia sebelum pemesanan']},fullbody:{name:'Hologram Full Body',icon:'',tag:'Exclusive',price:'20.000',priceNum:20000,desc:'Pilihan tampilan hologram untuk area karakter.',features:['Detail tampilan hologram','Informasi produk sebelum pemesanan','Kesesuaian mengikuti detail produk']},easydrag:{name:'Easy Drag',icon:'',tag:'Best Seller',price:'20.000',priceNum:20000,desc:'Produk pengaturan kontrol dan sensitivitas.',features:['Informasi pengaturan produk','Panduan penggunaan','Detail kompatibilitas sebelum pemesanan']},bebasrequest:{name:'Bebas Request',icon:'',tag:'Custom',price:'35.000',priceNum:35000,desc:'Ajukan permintaan tampilan atau kombinasi warna khusus.',features:['Permintaan desain khusus','Pilihan warna','Detail kebutuhan dibahas sebelum pemesanan']}};
var userName='';
var currentProductKey='senjata';
var selectedPayment=null,selectedNumber=null;
var cart=[],checkoutItems=[],previousPage='page-home';
var allTestimoni=[],testimoniBulanIni=[];
var tgChatId='',activeOrder=null,orderRef=null,pollTimer=null,pollStartId=0,lastDecision=null;
var bebasFile=null,bebasNotes='',bebasSent=false,bebasOrderId=null,bebasAvailable=false;
var appliedVoucher=null,proofFile=null;
var VOUCHERS={};
var DEFAULT_VOUCHERS={'HOLOGUN5K':{code:'HOLOGUN5K',productKey:'senjata',discountPerUnit:15000,label:'Hologram Senjata jadi Rp 5.000'}};
var freeItems=[],processedMsgIds={};
var wishlist=[],appliedReferral=null;
var myReferralBalance=0;
var referralListenerRef=null,referralLogListenerRef=null;
var chatPendingImage=null;
var CHAT_IMG_MAX_DIM=900,CHAT_IMG_QUALITY=0.72;
var allNotifs=[];
var seenNotifIds=[];
var lastSeenAdminMsgId=null;

/* ═══ FINGERPRINT & BLOCK ═══ */
var MY_FINGERPRINT=null;
var IS_BLOCKED=false;
var blockCheckTimer=null;
var blockCountdownTimer=null;
var currentBlockData=null;

try{var pArr=JSON.parse(localStorage.getItem('hs_processed_msgs')||'[]');for(var pI=0;pI<pArr.length;pI++)processedMsgIds[pArr[pI]]=true;}catch(e){}
try{tgChatId=TELEGRAM_ADMIN_CHAT_ID||localStorage.getItem('hs_tg_chat_id')||'';}catch(e){tgChatId='';}
try{wishlist=JSON.parse(localStorage.getItem('hs_wishlist')||'[]');}catch(e){wishlist=[];}
try{seenNotifIds=JSON.parse(localStorage.getItem('hs_seen_notifs')||'[]');}catch(e){seenNotifIds=[];}
try{lastSeenAdminMsgId=localStorage.getItem('hs_last_admin_msg')||null;}catch(e){}

function getStartOfMonth(){var d=new Date();d.setDate(1);d.setHours(0,0,0,0);return d.getTime();}
function getCurrentMonthKey(){var d=new Date();return d.getFullYear()+'-'+String(d.getMonth()+1).padStart(2,'0');}
function getCurrentMonthLabel(){var b=['Januari','Februari','Maret','April','Mei','Juni','Juli','Agustus','September','Oktober','November','Desember'];var d=new Date();return b[d.getMonth()]+' '+d.getFullYear();}
function $(id){return document.getElementById(id);}
function formatRp(num){var s=String(Math.round(num)||0),out='',count=0;for(var i=s.length-1;i>=0;i--){out=s[i]+out;count++;if(count%3===0&&i>0)out='.'+out;}return out;}
function formatRpShort(num){if(num>=1000000)return(num/1000000).toFixed(1).replace('.0','')+'jt';if(num>=1000)return(num/1000).toFixed(0)+'rb';return String(num);}
function formatFileSize(b){if(b<1024)return b+' B';if(b<1024*1024)return(b/1024).toFixed(1)+' KB';return(b/(1024*1024)).toFixed(2)+' MB';}
function escHtml(s){return String(s==null?'':s).replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;');}
function stripHtml(html){var t=document.createElement('div');t.innerHTML=html||'';return(t.textContent||t.innerText||'').trim();}
function showToast(msg){var t=$('toast');if(!t)return;$('toastMsg').textContent=msg;t.classList.add('show');setTimeout(function(){t.classList.remove('show');},2200);}
function showPage(id){var pages=document.querySelectorAll('.page');for(var i=0;i<pages.length;i++)pages[i].classList.remove('active');var target=$(id);if(target){target.classList.add('active');window.scrollTo(0,0);}}

async function initProducts(){
  if(!supabaseClient){products=JSON.parse(JSON.stringify(DEFAULT_PRODUCTS));for(var dk in products){products[dk].key=dk;products[dk].isCustom=(dk==='bebasrequest');}renderProductsGrid();return;}
  var result=await supabaseClient.from('products').select('id,slug,legacy_key,name,description,price,image_path,tag,features,sort_order,is_active').eq('is_active',true).order('sort_order');
  if(result.error){console.error('Supabase products:',result.error);showToast('Katalog belum dapat dimuat');return;}
  var next={};(result.data||[]).forEach(function(row){var key=row.legacy_key||row.slug;var image='';if(row.image_path){if(/^https:\/\//i.test(row.image_path))image=row.image_path;else{var pub=supabaseClient.storage.from('product-media').getPublicUrl(row.image_path);image=pub.data&&pub.data.publicUrl?pub.data.publicUrl:'';}}
    next[key]={key:key,slug:row.slug,id:row.id,name:row.name,desc:row.description||'',descShort:(row.description||'').slice(0,100),priceNum:Number(row.price)||0,price:formatRp(Number(row.price)||0),tag:row.tag||'Premium',features:Array.isArray(row.features)?row.features:[],image:image,order:row.sort_order||0,isCustom:key==='bebasrequest'};
  });
  if(Object.keys(next).length)products=next;else products={};
  renderProductsGrid();
  var pp=$('page-product');if(pp&&pp.classList.contains('active')&&currentProductKey&&products[currentProductKey])updateProductDetail(currentProductKey);
}
async function initVouchers(){VOUCHERS={};if(!supabaseClient){VOUCHERS=JSON.parse(JSON.stringify(DEFAULT_VOUCHERS));return;}var r=await supabaseClient.from('vouchers').select('code,product_slug,discount_per_unit,label').eq('is_active',true);if(r.error){console.warn('Voucher load:',r.error);VOUCHERS=JSON.parse(JSON.stringify(DEFAULT_VOUCHERS));return;}var next={};(r.data||[]).forEach(function(v){next[v.code]={code:v.code,productKey:v.product_slug,discountPerUnit:Number(v.discount_per_unit)||0,label:v.label||v.code};});VOUCHERS=next;}

function renderProductsGrid(){var grid=document.getElementById('productsGrid');if(!grid)return;var arr=[];for(var k in products)if(products.hasOwnProperty(k))arr.push(products[k]);arr.sort(function(a,b){return(a.order||0)-(b.order||0);});if(arr.length===0){grid.innerHTML='<div class="cart-empty" style="grid-column:1/-1;"><div class="cart-empty-icon">'+ico('package')+'</div><div class="cart-empty-title">BELUM ADA PRODUK</div></div>';return;}var html='';for(var i=0;i<arr.length;i++){var p=arr[i],key=p.key,isCustom=!!p.isCustom;var cardClass='product-card'+(isCustom?' custom-card':'');var hasImage=!!(p.image&&String(p.image).trim());var iconClass='product-icon'+(hasImage?'':' empty');var iconHtml=hasImage?'<img src="'+escHtml(p.image)+'" alt="" loading="lazy">':'';var priceDisplay=p.price||formatRp(p.priceNum||0);var shortDesc=p.descShort||stripHtml(p.desc||'').slice(0,90);var inWish=wishlist.indexOf(key)>-1;html+='<div class="'+cardClass+'" style="position:relative;">';html+='<button class="wishlist-btn'+(inWish?' active':'')+'" data-wish="'+escHtml(key)+'" type="button">'+ico('heart',inWish?'fill':'')+'</button>';html+='<div class="product-card-body" data-detail="'+escHtml(key)+'"><div class="'+iconClass+'">'+iconHtml+'</div><h3 class="product-name">'+escHtml(p.name)+'</h3><p class="product-desc">'+escHtml(shortDesc)+'</p><div class="product-meta"><span class="product-tag">'+escHtml(p.tag||'PRODUK')+'</span><span class="product-price">Rp '+escHtml(priceDisplay)+'</span></div></div><div class="product-actions">';html+='<button class="btn-card btn-card-detail" data-detail="'+escHtml(key)+'">DETAIL</button>';if(isCustom)html+='<button class="btn-card btn-card-cart" data-bebas="1" data-prodkey="'+escHtml(key)+'">'+ico('edit')+' REQUEST</button>';else html+='<button class="btn-card btn-card-cart" data-cart="'+escHtml(key)+'">+ KERANJANG</button>';html+='</div></div>';}grid.innerHTML=html;attachProductListeners();}
function attachProductListeners(){var grid=document.getElementById('productsGrid');if(!grid)return;grid.querySelectorAll('[data-detail]').forEach(function(btn){btn.addEventListener('click',function(e){e.preventDefault();e.stopPropagation();var key=btn.getAttribute('data-detail');var p=products[key];if(!p)return;if(p.isCustom)setupPayment([{key:key,qty:1}],p.priceNum||0);else{updateProductDetail(key);previousPage='page-home';showPage('page-product');}});});grid.querySelectorAll('[data-cart]').forEach(function(btn){btn.addEventListener('click',function(e){e.preventDefault();e.stopPropagation();addToCart(btn.getAttribute('data-cart'));});});grid.querySelectorAll('[data-bebas]').forEach(function(btn){btn.addEventListener('click',function(e){e.preventDefault();e.stopPropagation();var key=btn.getAttribute('data-prodkey');var p=products[key];setupPayment([{key:key,qty:1}],p.priceNum||0);});});grid.querySelectorAll('[data-wish]').forEach(function(btn){btn.addEventListener('click',function(e){e.preventDefault();e.stopPropagation();toggleWishlist(btn.getAttribute('data-wish'));});});}

function initTestimonialsData(){allTestimoni=[];testimoniBulanIni=[];processTestimoni();}

function processTestimoni(){var sm=getStartOfMonth();testimoniBulanIni=[];for(var i=0;i<allTestimoni.length;i++)if(allTestimoni[i].time>=sm)testimoniBulanIni.push(allTestimoni[i]);testimoniBulanIni.sort(function(a,b){return b.time-a.time;});var tp=document.getElementById('page-testimoni');if(tp&&tp.classList.contains('active'))renderLeaderboard();if(userName)updateDrawerUser();}
function addTestimoni(){/* Ringkasan pembeli hanya berasal dari transaksi yang diverifikasi server. */}
function getLeaderboard(){var um={};for(var i=0;i<testimoniBulanIni.length;i++){var t=testimoniBulanIni[i];if(!um[t.name])um[t.name]={name:t.name,total:0,count:0,lastProduct:t.product,lastTime:t.time};um[t.name].total+=t.amount;um[t.name].count++;if(t.time>um[t.name].lastTime){um[t.name].lastTime=t.time;um[t.name].lastProduct=t.product;}}var arr=[];for(var k in um)if(um.hasOwnProperty(k))arr.push(um[k]);arr.sort(function(a,b){if(b.total!==a.total)return b.total-a.total;return b.lastTime-a.lastTime;});for(var j=0;j<arr.length;j++)arr[j].rank=j+1;return arr;}
function getUserRank(n){var b=getLeaderboard();for(var i=0;i<b.length;i++)if(b[i].name===n)return b[i].rank;return null;}
function getUserTotal(n){var t=0;for(var i=0;i<testimoniBulanIni.length;i++)if(testimoniBulanIni[i].name===n)t+=testimoniBulanIni[i].amount;return t;}
function timeAgo(ts){var d=Math.floor((Date.now()-ts)/1000);if(d<60)return'Baru saja';if(d<3600)return Math.floor(d/60)+'m lalu';if(d<86400)return Math.floor(d/3600)+'j lalu';return Math.floor(d/86400)+'h lalu';}
function renderLeaderboard(){var list=$('testiList'),board=getLeaderboard();$('monthBadge').innerHTML=ico('calendar')+' '+getCurrentMonthLabel();if(board.length===0){list.innerHTML='<div class="cart-empty"><div class="cart-empty-title">Belum ada data transaksi</div><div class="cart-empty-desc">Ringkasan akan muncul setelah transaksi tercatat.</div></div>';$('statPembeli').textContent='0';$('statTransaksi').textContent='0';$('statTotal').textContent='Rp 0';return;}var tTr=testimoniBulanIni.length,tPb=board.length,tPd=0;for(var s=0;s<testimoniBulanIni.length;s++)tPd+=testimoniBulanIni[s].amount;$('statPembeli').textContent=tPb;$('statTransaksi').textContent=tTr;$('statTotal').textContent='Rp '+formatRpShort(tPd);var html='';for(var i=0;i<board.length;i++){var u=board[i],rank=u.rank;var rc=rank<=3?'rank-'+rank:'';var isMe=(u.name===userName)?'is-me':'';var crown=rank===1?'<div class="crown-icon">'+ico('crown')+'</div>':'';var bc='';bc='#'+rank;var mb=(u.name===userName)?' <span class="me-badge">KAMU</span>':'';html+='<div class="testi-item '+rc+' '+isMe+'">'+crown+'<div class="testi-rank-badge">'+bc+'</div><div class="testi-info"><div style="display:flex;align-items:center;gap:6px;margin-bottom:4px;"><div class="testi-name">'+escHtml(u.name)+'</div>'+mb+'</div><div style="font-size:11.5px;color:var(--text-2);">'+u.count+'x transaksi • '+timeAgo(u.lastTime)+'</div></div><div class="testi-total"><div class="testi-total-label">Total</div><div class="testi-total-value">Rp '+formatRpShort(u.total)+'</div></div></div>';}list.innerHTML=html;}


function addToCart(key){if(!products[key])return;var found=false;for(var i=0;i<cart.length;i++)if(cart[i].key===key){cart[i].qty++;found=true;break;}if(!found)cart.push({key:key,qty:1});updateCartBadge();showToast(''+products[key].name+' ditambah!');}
function updateCartBadge(){var total=0;for(var i=0;i<cart.length;i++)total+=cart[i].qty;var badge=$('cartBadge');badge.textContent=total;badge.style.display=total>0?'flex':'none';var mb=$('cartMenuBadge');if(mb){mb.textContent=total;mb.style.display=total>0?'inline-block':'none';}}
function renderCart(){var list=$('cartList'),wrap=$('cartSummaryWrap');if(cart.length===0){list.innerHTML='<div class="cart-empty"><div class="cart-empty-icon">'+ico('cart')+'</div><div class="cart-empty-title">KERANJANG KOSONG</div><div class="cart-empty-desc">Yuk pilih produk dulu!</div><button class="btn btn-primary" id="btnGoShop" style="max-width:200px;margin:0 auto;display:flex;">MULAI BELANJA</button></div>';wrap.style.display='none';var gs=$('btnGoShop');if(gs)gs.addEventListener('click',function(){showPage('page-home');});return;}wrap.style.display='block';var html='',ti=0,tp=0;for(var i=0;i<cart.length;i++){var item=cart[i],p=products[item.key];if(!p)continue;var sub=(p.priceNum||0)*item.qty;ti+=item.qty;tp+=sub;var iconHtml=(p.image&&String(p.image).trim())?'<img src="'+escHtml(p.image)+'" alt="">':'<span style="font-size:9px;font-weight:800;color:var(--text-3);">N/A</span>';html+='<div class="cart-item"><div class="cart-item-icon">'+iconHtml+'</div><div class="cart-item-info"><div class="cart-item-name">'+escHtml(p.name)+'</div><div class="cart-item-price">Rp '+formatRp(sub)+'</div></div><div class="cart-item-qty"><button class="qty-btn" data-qty-minus="'+item.key+'">−</button><div class="qty-num">'+item.qty+'</div><button class="qty-btn" data-qty-plus="'+item.key+'">+</button></div><button class="cart-item-remove" data-remove="'+item.key+'" aria-label="Hapus">'+ico('x')+'</button></div>';}list.innerHTML=html;$('cartTotalItems').textContent=ti+' item';$('cartTotalPrice').textContent=formatRp(tp);list.querySelectorAll('[data-qty-minus]').forEach(function(btn){btn.addEventListener('click',function(){changeQty(btn.getAttribute('data-qty-minus'),-1);});});list.querySelectorAll('[data-qty-plus]').forEach(function(btn){btn.addEventListener('click',function(){changeQty(btn.getAttribute('data-qty-plus'),1);});});list.querySelectorAll('[data-remove]').forEach(function(btn){btn.addEventListener('click',function(){removeFromCart(btn.getAttribute('data-remove'));});});}
function changeQty(key,delta){for(var i=0;i<cart.length;i++)if(cart[i].key===key){cart[i].qty+=delta;if(cart[i].qty<=0)cart.splice(i,1);break;}updateCartBadge();renderCart();}
function removeFromCart(key){for(var i=0;i<cart.length;i++)if(cart[i].key===key){cart.splice(i,1);break;}updateCartBadge();renderCart();showToast('Produk dihapus');}
function updateProductDetail(key){var p=products[key];if(!p)return;currentProductKey=key;var hasImage=!!(p.image&&String(p.image).trim());var iconEl=$('pd-icon');if(hasImage){iconEl.className='pd-icon';iconEl.innerHTML='<img src="'+escHtml(p.image)+'" alt="">';}else{iconEl.className='pd-icon empty';iconEl.innerHTML='';}$('pd-name').textContent=p.name;$('pd-tag').textContent=p.tag||'PRODUK';$('pd-desc').textContent=stripHtml(p.desc||'');$('pd-price').textContent=p.price||formatRp(p.priceNum||0);var html='';var feats=p.features||[];for(var i=0;i<feats.length;i++)html+='<div class="feature-item"><div class="feature-check">✓</div><span>'+escHtml(feats[i])+'</span></div>';$('pd-features-list').innerHTML=html;}

function setupPayment(items,totalPrice){if(!supabaseUser||supabaseUser.is_anonymous){pendingCheckout={items:items.map(function(x){return {key:x.key,qty:x.qty};}),total:totalPrice};showAuthModal('login');return;}checkoutItems=items;appliedVoucher=null;appliedReferral=null;var be=$('buyerEmail');if(be){be.value=supabaseUser.email||'';be.readOnly=true;}var el=$('otpStatus');if(el){el.classList.remove('show');el.innerHTML='';}var rInp=$('referralInput');if(rInp){rInp.disabled=false;}var rBtn=$('referralBtn');if(rBtn){rBtn.disabled=false;rBtn.textContent='PAKAI';}try{var incoming=localStorage.getItem('hs_incoming_ref');if(incoming&&rInp&&!rInp.value){rInp.value=incoming;}}catch(e){}showReferralInfo('','');var names=[];for(var i=0;i<items.length;i++){var p=products[items[i].key];if(!p)continue;names.push(p.name+(items[i].qty>1?' ×'+items[i].qty:''));}$('pay-product-name').textContent=names.join(', ');$('payUserName').textContent=userName;resetPayment();resetVoucherUI();resetProofUI();updatePayTotals();showPage('page-payment');}
function updatePayTotals(){
  var subtotal=0;for(var i=0;i<checkoutItems.length;i++){var p=products[checkoutItems[i].key];if(!p)continue;subtotal+=(Number(p.priceNum)||0)*checkoutItems[i].qty;}
  var discount=0;if(appliedVoucher){for(var j=0;j<checkoutItems.length;j++){if(checkoutItems[j].key===appliedVoucher.productKey){discount=Number(appliedVoucher.discountPerUnit||0)*checkoutItems[j].qty;break;}}}
  discount=Math.min(discount,subtotal);var total=subtotal-discount;
  $('paySubtotal').textContent=formatRp(subtotal);$('pay-price').textContent=formatRp(total);$('payDetailAmount').textContent=formatRp(total);
  if(discount>0){$('payDiscountRow').classList.remove('hidden');$('payDiscount').textContent=formatRp(discount);}else{$('payDiscountRow').classList.add('hidden');}
  $('payReferralRow').classList.add('hidden');$('payBalanceRow').classList.add('hidden');
  return{subtotal:subtotal,discount:discount,referral:0,balance:0,total:total};
}
function resetVoucherUI(){var vi=$('voucherInput');if(vi){vi.value='';vi.disabled=false;}var vb=$('voucherBtn');if(vb){vb.disabled=false;vb.textContent='PAKAI';}showVoucherInfo('','');}
function showVoucherInfo(msg,cls){var el=$('voucherInfo');if(!el)return;if(!msg){el.classList.remove('show');el.textContent='';return;}el.textContent=msg;el.className='voucher-info show '+(cls||'');}
function showReferralInfo(msg,cls){var el=$('referralInfo');if(!el)return;if(!msg){el.classList.remove('show');el.textContent='';return;}el.textContent=msg;el.className='voucher-info show '+(cls||'');}
function resetProofUI(){proofFile=null;var pi=$('proofFileInput');if(pi)pi.value='';var pp=$('proofFilePreview');if(pp)pp.style.display='none';var pd=$('proofDropZone');if(pd)pd.style.display='block';}
function resetPayment(){var items=document.querySelectorAll('.payment-item');for(var i=0;i<items.length;i++)items[i].classList.remove('active');$('payDetailBox').classList.remove('show');selectedPayment=null;selectedNumber=null;}

function getMyReferralCode(){return userName?userName.toUpperCase().replace(/[^A-Z0-9]/g,'').slice(0,12):'';}
function ensureReferralProfile(){loadMyReferralInfo();}
function loadMyReferralInfo(){var code=getMyReferralCode();var codeEl=$('myRefCode');if(codeEl)codeEl.textContent=code||'-';myReferralBalance=0;var b1=$('myRefBalance');if(b1)b1.textContent='Rp 0';var b2=$('refDrawerBadge');if(b2)b2.textContent='Rp 0';var list=$('refHistoryList');if(list)list.innerHTML='<div class="cart-empty" style="padding:30px;"><div class="cart-empty-title">FITUR REFERRAL SEDANG DINONAKTIFKAN</div></div>'; }
function creditReferrer(){/* Referral rewards must be credited by a verified server-side workflow. */}
function buildShareMessage(){return 'Yuk beli hologram di HologramStore!\n\nPakai kode referral gue: *'+getMyReferralCode()+'*\nKamu dapat DISKON Rp 5.000!\n\nOrder di sini: '+buildShareLink();}
function initReferralShare(){var codeEl=$('myRefCode');if(codeEl)codeEl.textContent=getMyReferralCode();var btnCopyCode=$('btnCopyRefCode');if(btnCopyCode)btnCopyCode.addEventListener('click',function(){copyToClipboard(getMyReferralCode());showToast('✓ Kode disalin!');});var shareWa=$('shareWa');if(shareWa)shareWa.addEventListener('click',function(){window.open('https://wa.me/?text='+encodeURIComponent(buildShareMessage()),'_blank');});var shareTg=$('shareTg');if(shareTg)shareTg.addEventListener('click',function(){window.open('https://t.me/share/url?url='+encodeURIComponent(buildShareLink())+'&text='+encodeURIComponent(buildShareMessage()),'_blank');});var shareCopy=$('shareCopy');if(shareCopy)shareCopy.addEventListener('click',function(){copyToClipboard(buildShareLink());showToast('Link disalin!');});var shareNative=$('shareNative');if(shareNative)shareNative.addEventListener('click',function(){if(navigator.share){navigator.share({title:'HologramStore',text:buildShareMessage(),url:buildShareLink()}).catch(function(){});}else{copyToClipboard(buildShareMessage());showToast('Pesan disalin!');}});}
function copyToClipboard(text){try{var t=document.createElement('textarea');t.value=text;t.style.position='fixed';t.style.left='-9999px';document.body.appendChild(t);t.select();document.execCommand('copy');document.body.removeChild(t);}catch(e){if(navigator.clipboard)navigator.clipboard.writeText(text);}}

function openDrawer(){$('menuDrawer').classList.add('show');$('menuOverlay').classList.add('show');updateDrawerUser();}
function closeDrawer(){$('menuDrawer').classList.remove('show');$('menuOverlay').classList.remove('show');}
function updateDrawerUser(){$('drawerAvatar').textContent=userName.charAt(0).toUpperCase();$('drawerName').textContent=userName;var rank=getUserRank(userName),total=getUserTotal(userName),tier=$('drawerTier');if(rank===null||total===0)tier.textContent='— Belum ada transaksi';else{var medal='';tier.textContent='Rank #'+rank+' • Rp '+formatRpShort(total);}}

/* ═══════════ FINGERPRINT & BLOCK SYSTEM ═══════════ */
async function generateFingerprint(){
  var components=[];
  try{
    components.push(navigator.userAgent||'');
    components.push(navigator.language||'');
    components.push((screen.width||0)+'x'+(screen.height||0));
    components.push(String(screen.colorDepth||0));
    components.push(String(new Date().getTimezoneOffset()));
    components.push(String(navigator.hardwareConcurrency||0));
    components.push(String(navigator.platform||''));
    components.push(String(navigator.maxTouchPoints||0));
  }catch(e){}
  try{
    var canvas=document.createElement('canvas');
    canvas.width=220;canvas.height=40;
    var ctx=canvas.getContext('2d');
    ctx.textBaseline='top';
    ctx.font='14px "Arial"';
    ctx.textBaseline='alphabetic';
    ctx.fillStyle='#f60';
    ctx.fillRect(125,1,62,20);
    ctx.fillStyle='#069';
    ctx.fillText('HoloStore-FP!@#2025',2,15);
    ctx.fillStyle='rgba(102,204,0,0.7)';
    ctx.fillText('HoloStore-FP!@#2025',4,17);
    components.push(canvas.toDataURL().slice(-60));
  }catch(e){}
  try{
    var canvas2=document.createElement('canvas');
    var gl=canvas2.getContext('webgl')||canvas2.getContext('experimental-webgl');
    if(gl){
      var dbg=gl.getExtension('WEBGL_debug_renderer_info');
      if(dbg){
        components.push(gl.getParameter(dbg.UNMASKED_VENDOR_WEBGL)||'');
        components.push(gl.getParameter(dbg.UNMASKED_RENDERER_WEBGL)||'');
      }
    }
  }catch(e){}
  var str=components.join('|||');
  if(window.crypto&&window.crypto.subtle){
    try{
      var buf=new TextEncoder().encode(str);
      var h=await crypto.subtle.digest('SHA-256',buf);
      return 'fp_'+Array.from(new Uint8Array(h)).map(function(b){return b.toString(16).padStart(2,'0');}).join('').slice(0,24);
    }catch(e){}
  }
  var hash=0;
  for(var i=0;i<str.length;i++){hash=((hash<<5)-hash)+str.charCodeAt(i);hash=hash&hash;}
  return 'fp_'+Math.abs(hash).toString(16)+'_'+str.length.toString(16);
}

function isBlockExpired(item){
  if(!item) return true;
  if(!item.expiresAt||item.expiresAt===0) return false;
  return Date.now()>=item.expiresAt;
}

function fmtDuration(ms){
  if(!ms||ms<=0) return 'Permanen';
  var d=Math.floor(ms/86400000);
  var h=Math.floor((ms%86400000)/3600000);
  var m=Math.floor((ms%3600000)/60000);
  var s=Math.floor((ms%60000)/1000);
  if(d>0) return d+' hari '+(h>0?h+' jam':'');
  if(h>0) return h+' jam '+(m>0?m+' menit':'');
  if(m>0) return m+' menit '+(s>0?s+' detik':'');
  return s+' detik';
}

function fmtCountdown(ms){
  if(ms<=0) return '00:00:00';
  var d=Math.floor(ms/86400000);
  var h=Math.floor((ms%86400000)/3600000);
  var m=Math.floor((ms%3600000)/60000);
  var s=Math.floor((ms%60000)/1000);
  var hh=String(h).padStart(2,'0');
  var mm=String(m).padStart(2,'0');
  var ss=String(s).padStart(2,'0');
  if(d>0) return d+'d '+hh+':'+mm+':'+ss;
  return hh+':'+mm+':'+ss;
}

function showBlockedScreen(data){
  var screen=document.getElementById('blockedScreen');
  if(!screen) return;
  screen.style.display='flex';
  var reasonEl=document.getElementById('blockedReason');
  if(reasonEl&&data.reason){
    reasonEl.textContent='Alasan: '+data.reason;
    reasonEl.style.display='block';
  }
  var auth=document.getElementById('authOverlay');
  if(auth) auth.classList.remove('show');
  var app=document.getElementById('app');
  if(app) app.style.display='none';
  IS_BLOCKED=true;
  currentBlockData=data;
  
  var timerBox=document.getElementById('blockedTimerBox');
  var permBox=document.getElementById('blockedPermanent');
  var untilEl=document.getElementById('blockedUntil');
  
  if(!data.expiresAt||data.expiresAt===0){
    if(timerBox) timerBox.style.display='none';
    if(permBox) permBox.style.display='block';
    if(blockCountdownTimer) clearInterval(blockCountdownTimer);
  }else{
    if(timerBox) timerBox.style.display='block';
    if(permBox) permBox.style.display='none';
    if(untilEl){
      var dt=new Date(data.expiresAt);
      untilEl.textContent='Otomatis dibuka: '+dt.toLocaleString('id-ID',{day:'2-digit',month:'short',year:'numeric',hour:'2-digit',minute:'2-digit'});
    }
    startBlockCountdown();
  }
  
  // Cek tiap 5 detik apakah sudah expired
  if(blockCheckTimer) clearInterval(blockCheckTimer);
  blockCheckTimer=setInterval(recheckBlockStatus,5000);
}

function startBlockCountdown(){
  if(blockCountdownTimer) clearInterval(blockCountdownTimer);
  var el=document.getElementById('blockedTimer');
  function tick(){
    if(!currentBlockData||!currentBlockData.expiresAt){return;}
    var left=currentBlockData.expiresAt-Date.now();
    if(left<=0){
      if(el) el.textContent='00:00:00';
      clearInterval(blockCountdownTimer);
      recheckBlockStatus();
      return;
    }
    if(el) el.textContent=fmtCountdown(left);
  }
  tick();
  blockCountdownTimer=setInterval(tick,1000);
}

async function recheckBlockStatus(){return true;}
async function checkBlockStatus(){return {blocked:false};}

var authMode='login';
var pendingCheckout=null;
function showAuthModal(mode){
  authMode=mode==='signup'?'signup':'login';
  var overlay=$('authOverlay');if(!overlay)return;
  $('authTitle').textContent=authMode==='signup'?'Buat akun HoloStore':'Masuk untuk membeli';
  $('authDesc').textContent=authMode==='signup'?'Daftar menggunakan email dan password.':'Gunakan email dan password akun HoloStore kamu.';
  $('authSubmit').textContent=authMode==='signup'?'BUAT AKUN':'MASUK';
  $('authPassword').autocomplete=authMode==='signup'?'new-password':'current-password';
  $('authSwitchText').textContent=authMode==='signup'?'Sudah punya akun?':'Belum punya akun?';
  $('authSwitch').textContent=authMode==='signup'?'Masuk':'Daftar';
  $('authMessage').textContent='';overlay.classList.add('show');
  setTimeout(function(){var email=$('authEmail');if(email&&!email.value)email.focus();else $('authPassword').focus();},80);
}
function hideAuthModal(){var overlay=$('authOverlay');if(overlay)overlay.classList.remove('show');}
function applyCustomerSession(user){
  if(!user||user.is_anonymous)return;
  var changed=!supabaseUser||supabaseUser.id!==user.id;
  supabaseUser=user;supabaseReady=true;userName=(user.user_metadata&&user.user_metadata.display_name)||'Pelanggan';
  var email=user.email||'';
  if($('userName'))$('userName').textContent=userName;
  if($('userAvatar'))$('userAvatar').textContent='P';
  if($('greetName'))$('greetName').textContent=userName;
  if($('succThanksName'))$('succThanksName').textContent=userName;
  if($('succ-nama'))$('succ-nama').textContent=userName;
  if($('payUserName'))$('payUserName').textContent=userName;
  if($('buyerEmail')){$('buyerEmail').value=email;$('buyerEmail').readOnly=true;}
  hideAuthModal();
  if(changed){
    try{ensureReferralProfile();}catch(e){console.warn('Referral profile:',e);}
    try{loadMyReferralInfo();}catch(e){}
    try{initReferralShare();}catch(e){}
    try{initVouchers();}catch(e){}
    try{initChat();}catch(e){}
  }
  if(pendingCheckout){var next=pendingCheckout;pendingCheckout=null;setupPayment(next.items,next.total);}
}
async function submitCustomerAuth(event){
  if(event)event.preventDefault();
  var email=($('authEmail').value||'').trim().toLowerCase();
  var password=$('authPassword').value||'';
  var message=$('authMessage'),submit=$('authSubmit');
  if(!email||!password){message.textContent='Email dan password wajib diisi.';return;}
  if(password.length<6){message.textContent='Password minimal 6 karakter.';return;}
  submit.disabled=true;submit.textContent=authMode==='signup'?'MEMBUAT AKUN...':'MEMERIKSA...';message.textContent='';
  try{
    if(!supabaseClient)await initSupabaseAuth();
    if(authMode==='signup'){
      var created=await supabaseClient.auth.signUp({email:email,password:password});
      if(created.error)throw created.error;
      if(created.data&&created.data.session&&created.data.user){applyCustomerSession(created.data.user);showToast('Akun berhasil dibuat.');}
      else{
        message.textContent='Akun dibuat. Periksa email untuk konfirmasi, lalu masuk dengan password yang sama.';
        authMode='login';$('authTitle').textContent='Konfirmasi email';
        $('authDesc').textContent='Setelah email dikonfirmasi, masuk untuk melanjutkan pembelian.';
        $('authSubmit').textContent='MASUK';$('authSwitchText').textContent='Belum punya akun?';$('authSwitch').textContent='Daftar';
      }
    }else{
      var signed=await supabaseClient.auth.signInWithPassword({email:email,password:password});
      if(signed.error)throw signed.error;
      if(!signed.data||!signed.data.user||signed.data.user.is_anonymous)throw new Error('Akun pelanggan tidak valid.');
      applyCustomerSession(signed.data.user);showToast('Berhasil masuk.');
    }
  }catch(err){
    console.error('Customer auth:',err);
    var msg=err&&err.message?err.message:'Autentikasi gagal.';
    if(/invalid login credentials/i.test(msg))msg='Email atau password salah.';
    if(/user already registered/i.test(msg))msg='Email sudah terdaftar. Pilih Masuk.';
    message.textContent=msg;
  }finally{submit.disabled=false;submit.textContent=authMode==='signup'?'BUAT AKUN':'MASUK';}
}
function loginUser(){return submitCustomerAuth();}
window.__loginUser=loginUser;

/* ═══ NOTIFIKASI MASSAL ═══ */
async function refreshBroadcasts(){
  if(!supabaseClient)return;
  var result=await supabaseClient.from('broadcasts').select('id,title,message,type,icon,cta_label,cta_url,is_active,created_at').eq('is_active',true).order('created_at',{ascending:false}).limit(50);
  if(result.error){console.warn('Broadcast load:',result.error);return;}
  allNotifs=(result.data||[]).map(function(row){return {_id:row.id,title:row.title,message:row.message,type:row.type,icon:row.icon,link:row.cta_url,linkLabel:row.cta_label,time:new Date(row.created_at).getTime(),active:row.is_active};});
  updateNotifBadge();
  var pg=$('page-notifs');if(pg&&pg.classList.contains('active'))renderNotifPage();
}
function initBroadcastsListener(){
  if(!supabaseClient)return;
  refreshBroadcasts().catch(function(e){console.warn(e);});
  if(window.__holoBroadcastChannel)supabaseClient.removeChannel(window.__holoBroadcastChannel);
  window.__holoBroadcastChannel=supabaseClient.channel('holo-public-broadcasts').on('postgres_changes',{event:'*',schema:'public',table:'broadcasts'},function(){refreshBroadcasts().catch(function(){});}).subscribe();
}
function markNotifSeen(id){if(seenNotifIds.indexOf(id)>-1)return;seenNotifIds.push(id);if(seenNotifIds.length>200)seenNotifIds=seenNotifIds.slice(-200);try{localStorage.setItem('hs_seen_notifs',JSON.stringify(seenNotifIds));}catch(e){}updateNotifBadge();}
function updateNotifBadge(){
  var unread=allNotifs.filter(function(x){return seenNotifIds.indexOf(x._id)===-1;}).length;
  var nb=$('notifBadge');if(nb){nb.textContent=unread;nb.style.display=unread>0?'flex':'none';}
  var mb=$('notifMenuBadge');if(mb){mb.textContent=unread;mb.style.display=unread>0?'inline-block':'none';}
}
var notifTypeCfg={info:{icon:ico('mega'),tag:'PENGUMUMAN',color:'#3b82f6',grad:'linear-gradient(135deg,#3b82f6,#1d4ed8)'},promo:{icon:ico('gift'),tag:'PROMO SPESIAL',color:'#f59e0b',grad:'linear-gradient(135deg,#f59e0b,#d97706)'},warning:{icon:ico('alert'),tag:'PENTING',color:'#ef4444',grad:'linear-gradient(135deg,#ef4444,#dc2626)'},success:{icon:ico('ok'),tag:'KABAR BAIK',color:'#10b981',grad:'linear-gradient(135deg,#10b981,#059669)'}};
var broadcastAutoTimer=null;
function showNotifPopup(b){
  var cfg=notifTypeCfg[b.type]||notifTypeCfg.info;
  var overlay=$('broadcastOverlay'),card=$('broadcastCard');
  if(!overlay||!card)return;
  $('broadcastIcon').innerHTML=cfg.icon;
  $('broadcastIcon').style.background=cfg.grad;
  $('broadcastTag').textContent=cfg.tag;
  $('broadcastTag').style.color=cfg.color;
  $('broadcastTitle').textContent=b.title||'Notifikasi';
  $('broadcastMsg').textContent=b.message||'';
  var cta=$('broadcastCta');
  var safeBroadcastLink='';
  try{var broadcastUrl=new URL(String(b.link||''));if(broadcastUrl.protocol==='https:')safeBroadcastLink=broadcastUrl.href;}catch(e){}
  if(safeBroadcastLink){cta.href=safeBroadcastLink;cta.rel='noopener noreferrer';cta.textContent=b.linkLabel||'Buka Link';cta.style.display='block';cta.style.background=cfg.grad;}
  else{cta.removeAttribute('href');cta.style.display='none';}
  overlay.style.display='flex';
  setTimeout(function(){card.style.transform='scale(1)';card.style.opacity='1';},40);
  var dur=(parseInt(b.duration)||15)*1000;
  var prog=$('broadcastProgress');
  prog.style.transition='none';prog.style.width='100%';
  setTimeout(function(){prog.style.transition='width '+dur+'ms linear';prog.style.width='0%';},100);
  clearTimeout(broadcastAutoTimer);
  broadcastAutoTimer=setTimeout(hideNotifPopup,dur);
  if(navigator.vibrate){try{navigator.vibrate([80,40,80]);}catch(e){}}
  try{var ctx=new (window.AudioContext||window.webkitAudioContext)();var now=ctx.currentTime;[660,990,1320].forEach(function(f,i){var o=ctx.createOscillator(),g=ctx.createGain();o.type='sine';o.frequency.value=f;g.gain.setValueAtTime(0.1,now+i*0.12);g.gain.exponentialRampToValueAtTime(0.001,now+i*0.12+0.35);o.connect(g);g.connect(ctx.destination);o.start(now+i*0.12);o.stop(now+i*0.12+0.35);});}catch(e){}
}
function hideNotifPopup(){
  var overlay=$('broadcastOverlay'),card=$('broadcastCard');
  if(!overlay||!card)return;
  card.style.transform='scale(.9)';card.style.opacity='0';
  clearTimeout(broadcastAutoTimer);
  setTimeout(function(){overlay.style.display='none';},300);
}
function renderNotifPage(){
  var list=$('notifList');if(!list)return;
  if(!allNotifs.length){list.innerHTML='<div class="cart-empty"><div class="cart-empty-icon">'+ico('bell')+'</div><div class="cart-empty-title">BELUM ADA NOTIFIKASI</div><div class="cart-empty-desc">Nanti kalau ada promo / pengumuman, muncul di sini.</div></div>';return;}
  var h='';
  allNotifs.forEach(function(n){
    var cfg=notifTypeCfg[n.type]||notifTypeCfg.info;
    var isUnread=seenNotifIds.indexOf(n._id)===-1;
    var tgl=n.time?new Date(n.time).toLocaleString('id-ID',{day:'2-digit',month:'short',year:'numeric',hour:'2-digit',minute:'2-digit'}):'-';
    h+='<div class="notif-item type-'+(n.type||'info')+(isUnread?' unread':'')+'">';
    h+='<div class="notif-item-head">';
    h+='<div class="notif-item-icon" style="background:'+cfg.grad+'">'+cfg.icon+'</div>';
    h+='<div class="notif-item-info"><div class="notif-item-title">'+escHtml(n.title||'-')+'</div><div class="notif-item-time">'+tgl+' • '+cfg.tag+'</div></div>';
    h+='</div>';
    h+='<div class="notif-item-body">'+escHtml(n.message||'')+'</div>';
    var safeNotifLink='';try{var notifUrl=new URL(n.link||'');if(notifUrl.protocol==='https:')safeNotifLink=notifUrl.href;}catch(e){}
    if(safeNotifLink)h+='<a class="notif-item-cta" href="'+escHtml(safeNotifLink)+'" target="_blank" rel="noopener noreferrer">'+escHtml(n.linkLabel||'Buka Link')+'</a>';
    h+='</div>';
  });
  list.innerHTML=h;
}
function openNotifPage(){
  showPage('page-notifs');
  allNotifs.forEach(function(n){markNotifSeen(n._id);});
  renderNotifPage();
  updateNotifBadge();
}

/* ═══ MAINTENANCE — Supabase read-only public setting ═══ */
async function checkMaintenance(){
  var el=$('maintenanceScreen');if(!el)return;
  if(!supabaseClient){el.style.display='none';return;}
  try{
    var r=await supabaseClient.from('site_settings').select('value').eq('key','maintenance').maybeSingle();
    var cfg=r.data&&r.data.value?r.data.value:{};
    if(cfg.enabled===true){$('maintenanceTitleShow').textContent=String(cfg.title||'Sedang Maintenance').slice(0,100);$('maintenanceMsgShow').textContent=String(cfg.message||'Kami sedang melakukan perbaikan.').slice(0,500);var eta=$('maintenanceEtaShow');if(eta){eta.textContent=String(cfg.eta||'').slice(0,100);eta.style.display=cfg.eta?'block':'none';}el.style.display='flex';}
    else el.style.display='none';
  }catch(e){console.warn('Maintenance setting unavailable:',e);el.style.display='none';}
}

/* MUSIC PLAYER */
var bgMusic,musicFab,musicPanel,musicPlayBtn,musicPrev,musicNext,musicProgressBar,musicProgressFill,musicProgressThumb,musicCurrentTimeEl,musicDurationEl,musicTitleEl,musicArtistEl,musicCoverEl,musicPlaylistEl;
var currentTrackIndex=0,musicPlaying=false,isSeeking=false;
function fmtTime(sec){if(!isFinite(sec)||sec<0)sec=0;return Math.floor(sec/60)+':'+String(Math.floor(sec%60)).padStart(2,'0');}
function resolveTgFileUrl(){return Promise.reject(new Error('Telegram file access is server-only.'));}
function loadMusicFromSupabase(){/* Playlist saat ini memakai daftar statis yang sudah disediakan. */}
function initMusic(){bgMusic=$('bgMusic');musicFab=$('musicFab');musicPanel=$('musicPanel');musicPlayBtn=$('musicPlayBtn');musicPrev=$('musicPrev');musicNext=$('musicNext');musicProgressBar=$('musicProgressBar');musicProgressFill=$('musicProgressFill');musicProgressThumb=$('musicProgressThumb');musicCurrentTimeEl=$('musicCurrentTime');musicDurationEl=$('musicDuration');musicTitleEl=$('musicTitle');musicArtistEl=$('musicArtist');musicCoverEl=$('musicCover');musicPlaylistEl=$('musicPlaylist');if(!bgMusic||!musicFab)return;bgMusic.volume=0.5;renderPlaylist();loadTrack(0,false);loadMusicFromSupabase();musicFab.addEventListener('click',function(){if(musicPanel.classList.contains('show'))musicPanel.classList.remove('show');else musicPanel.classList.add('show');});$('musicPanelClose').addEventListener('click',function(){musicPanel.classList.remove('show');});musicPlayBtn.addEventListener('click',function(){if(musicPlaying)musicPause();else musicPlay();});musicPrev.addEventListener('click',function(){var n=currentTrackIndex-1;if(n<0)n=MUSIC_PLAYLIST.length-1;loadTrack(n,true);});musicNext.addEventListener('click',function(){var n=(currentTrackIndex+1)%MUSIC_PLAYLIST.length;loadTrack(n,true);});musicProgressBar.addEventListener('click',seekFromEvent);bgMusic.addEventListener('timeupdate',updateProgress);bgMusic.addEventListener('loadedmetadata',updateProgress);bgMusic.addEventListener('ended',function(){loadTrack((currentTrackIndex+1)%MUSIC_PLAYLIST.length,true);});bgMusic.addEventListener('play',function(){musicPlaying=true;musicPlayBtn.innerHTML=ico('pause');musicFab.classList.remove('muted');});bgMusic.addEventListener('pause',function(){musicPlaying=false;musicPlayBtn.innerHTML=ico('play');});}
function seekFromEvent(e){if(!bgMusic.duration)return;var r=musicProgressBar.getBoundingClientRect();var x=(e.touches&&e.touches[0]?e.touches[0].clientX:e.clientX)-r.left;var pct=Math.max(0,Math.min(1,x/r.width));try{bgMusic.currentTime=pct*bgMusic.duration;}catch(err){}}
function updateProgress(){if(!bgMusic.duration)return;var pct=(bgMusic.currentTime/bgMusic.duration)*100;if(!isSeeking){musicProgressFill.style.width=pct+'%';musicProgressThumb.style.left=pct+'%';}musicCurrentTimeEl.textContent=fmtTime(bgMusic.currentTime);musicDurationEl.textContent=fmtTime(bgMusic.duration);}
function renderPlaylist(){var html='';for(var i=0;i<MUSIC_PLAYLIST.length;i++){var t=MUSIC_PLAYLIST[i];var ch=t.cover?'<img class="music-playlist-cover" src="'+escHtml(t.cover)+'" alt="">':'<div style="width:32px;height:32px;border-radius:8px;background:var(--surface);display:flex;align-items:center;justify-content:center;font-size:14px;flex-shrink:0;">'+(t.icon||'♪')+'</div>';html+='<button class="music-playlist-item" data-track="'+i+'">'+ch+'<div class="music-playlist-text"><div class="music-playlist-name">'+escHtml(t.title||'Unknown')+'</div><div class="music-playlist-dur">'+escHtml(t.artist||'-')+'</div></div></button>';}musicPlaylistEl.innerHTML=html;musicPlaylistEl.querySelectorAll('[data-track]').forEach(function(btn){btn.addEventListener('click',function(){loadTrack(parseInt(btn.getAttribute('data-track'),10),true);});});}
function updatePlaylistActive(){var items=musicPlaylistEl.querySelectorAll('[data-track]');for(var i=0;i<items.length;i++){var idx=parseInt(items[i].getAttribute('data-track'),10);if(idx===currentTrackIndex)items[i].classList.add('active');else items[i].classList.remove('active');}}
function loadTrack(index,autoplay){if(index<0||index>=MUSIC_PLAYLIST.length)return;currentTrackIndex=index;var t=MUSIC_PLAYLIST[index];musicTitleEl.textContent=t.title||'Unknown';musicArtistEl.textContent=t.artist||'HologramStore';if(t.cover){musicCoverEl.innerHTML='<img src="'+escHtml(t.cover)+'" alt="">';musicCoverEl.classList.add('has-image');}else{musicCoverEl.innerHTML='';musicCoverEl.textContent=t.icon||'♪';musicCoverEl.classList.remove('has-image');}musicProgressFill.style.width='0%';musicProgressThumb.style.left='0%';musicCurrentTimeEl.textContent='0:00';musicDurationEl.textContent='0:00';updatePlaylistActive();var doPlay=function(src){bgMusic.src=src;bgMusic.load();if(autoplay)musicPlay();};if(t.fileId)resolveTgFileUrl(t.fileId).then(doPlay).catch(function(){if(t.src)doPlay(t.src);});else if(t.src)doPlay(t.src);}
function musicPlay(){if(!bgMusic)return;bgMusic.play().then(function(){musicPlaying=true;musicPlayBtn.innerHTML=ico('pause');musicFab.classList.remove('muted');}).catch(function(){musicFab.classList.add('muted');var tp=function(){bgMusic.play().then(function(){musicPlaying=true;musicPlayBtn.innerHTML=ico('pause');musicFab.classList.remove('muted');}).catch(function(){});document.removeEventListener('touchstart',tp);document.removeEventListener('click',tp);};document.addEventListener('touchstart',tp,{once:true});document.addEventListener('click',tp,{once:true});});}
function musicPause(){if(!bgMusic)return;bgMusic.pause();musicPlaying=false;musicPlayBtn.innerHTML=ico('play');musicFab.classList.add('muted');}

function tgCall(){return Promise.reject(new Error('Akses Telegram langsung dari browser dinonaktifkan.'));}
function genOrderId(){var d=new Date(),p=function(n){return String(n).padStart(2,'0');};var code=''+d.getFullYear()+p(d.getMonth()+1)+p(d.getDate())+p(d.getHours())+p(d.getMinutes());return'HS'+code+Math.random().toString(36).slice(2,5).toUpperCase();}
function detectTgChatId(){return Promise.resolve(null);}
function buildOrderText(order){return 'Pesanan '+(order.id||'')+' — MENUNGGU KONFIRMASI ADMIN';}
function sendOrderToTelegram(){return Promise.reject(new Error('Order notifications run on Supabase Edge Functions.'));}
function setPendingNote(msg,cls){var el=$('pendingNote');if(!el)return;el.textContent=msg;el.className='pending-note'+(cls?' '+cls:'');}
function renderPendingPage(order){$('pendingOrderId').textContent=order.id;$('pend-nama').textContent=order.name;$('pend-email').textContent=order.email||'-';var pem=$('pend-email-show');if(pem)pem.textContent=order.email||'email kamu';$('pend-produk').textContent=order.itemsText;$('pend-metode').textContent=order.method;$('pend-price').textContent=formatRp(order.total);$('pendingTgBtn').href='https://t.me/'+TELEGRAM_ADMIN_USERNAME+'?text='+encodeURIComponent(buildOrderText(order));setPendingNote('Status akan otomatis berubah begitu admin konfirmasi.','');}
async function createOrder(order,localProofFile){
  try{
    if(!supabaseClient||!supabaseReady)await initSupabaseAuth();
    var auth=await supabaseClient.auth.getUser();if(auth.error||!auth.data.user)throw new Error('Sesi login tidak ditemukan. Silakan masuk ulang.');
    var user=auth.data.user;
    var requestId=localStorage.getItem('hs_checkout_request_id');if(!requestId){requestId=crypto.randomUUID();localStorage.setItem('hs_checkout_request_id',requestId);}
    var payload={buyer_name:order.name,buyer_email:order.email,payment_method:order.method,client_request_id:requestId,
      voucher_code:order.voucherCode||'',items:order.items.map(function(it){var p=products[it.key];return{slug:(p&&p.slug)||it.key,quantity:it.qty};})};
    var created=await supabaseClient.functions.invoke('create-order',{body:payload});
    if(created.error)throw new Error(created.error.message||'Server gagal membuat pesanan');
    if(!created.data||!created.data.order)throw new Error('Respons server tidak lengkap');
    var serverOrder=created.data.order;
    var ext=(localProofFile&&localProofFile.type==='image/png')?'png':(localProofFile&&localProofFile.type==='image/webp')?'webp':'jpg';
    if(!localProofFile)throw new Error('Bukti pembayaran tidak ditemukan');
    if(!/^image\/(jpeg|png|webp)$/.test(localProofFile.type)||localProofFile.size>5*1024*1024)throw new Error('Bukti harus JPG, PNG, atau WEBP maksimal 5 MB');
    var storagePath=user.id+'/'+serverOrder.id+'/proof-'+crypto.randomUUID()+'.'+ext;
    var uploaded=await supabaseClient.storage.from('payment-proofs').upload(storagePath,localProofFile,{contentType:localProofFile.type,upsert:false});
    if(uploaded.error)throw new Error('Upload bukti gagal: '+uploaded.error.message);
    var submission=await supabaseClient.from('payment_submissions').insert({order_id:serverOrder.id,user_id:user.id,storage_path:storagePath,status:'pending'});
    if(submission.error)throw new Error('Bukti tersimpan, tetapi catatan pembayaran gagal: '+submission.error.message);
    order.id=serverOrder.order_number;order.orderUuid=serverOrder.id;order.status=serverOrder.status;order.total=Number(serverOrder.total);order.totalText=formatRp(order.total);order.subtotal=Number(serverOrder.subtotal);order.discount=Number(serverOrder.discount_total);order.itemsText=order.items.map(function(it){var p=products[it.key];return(p?p.name:it.key)+(it.qty>1?' (x'+it.qty+')':'');}).join(', ');
    activeOrder=order;lastDecision=null;try{localStorage.setItem('hs_active_order',JSON.stringify(order));localStorage.removeItem('hs_checkout_request_id');}catch(e){}
    renderPendingPage(order);showPage('page-pending');
    var notice=await supabaseClient.functions.invoke('notify-order',{body:{order_id:serverOrder.id}});
    if(notice.error){console.warn('Admin notification:',notice.error);setPendingNote('Pesanan tersimpan dan bukti pembayaran sudah diunggah. Notifikasi admin belum aktif; admin perlu mengatur token Telegram di Supabase.','warn');}
    else setPendingNote('Pesanan dan bukti pembayaran berhasil dikirim. Menunggu konfirmasi admin.','ok');
    startPolling(serverOrder.id);
  }catch(err){console.error('Checkout error:',err);setPendingNote('Pesanan belum selesai: '+(err.message||'kesalahan tidak diketahui')+'. Jangan ulangi pembayaran sebelum memeriksa status pesanan.','warn');showToast('Checkout belum berhasil');}
}
function startPolling(orderId){stopPolling();pollTimer=setInterval(function(){checkOrderStatusManual();},10000);}
function stopPolling(){if(pollTimer){clearInterval(pollTimer);pollTimer=null;}}
function pollTelegram(){/* Telegram bot token and callbacks are server-side only. */}
function handleDecision(status,cq){if(lastDecision)return;lastDecision=status;if(cq){tgCall('answerCallbackQuery',{callback_query_id:cq.id,text:status==='confirmed'?'Dikonfirmasi':'Ditolak'});}setOrderStatus(activeOrder.id,status);stopPolling();if(orderRef){orderRef.off();orderRef=null;}if(status==='confirmed')onOrderConfirmed(activeOrder);else onOrderRejected(activeOrder);}
function setOrderStatus(orderId,status){try{var o=JSON.parse(localStorage.getItem('hs_active_order')||'null');if(o&&o.id===orderId){o.status=status;localStorage.setItem('hs_active_order',JSON.stringify(o));}}catch(e){}}
function listenOrderStatus(orderId){if(activeOrder&&activeOrder.orderUuid)startPolling(activeOrder.orderUuid);}
function onOrderConfirmed(order){$('succ-nama').textContent=order.name;$('succ-email').textContent=order.email||'-';var ses=$('succ-email-show');if(ses)ses.textContent=order.email||'-';$('succ-produk').textContent=order.itemsText;$('succ-metode').textContent=order.method;$('succ-price').textContent=formatRp(order.total);$('succThanksName').textContent=order.name;$('telegramBtn').href='https://t.me/'+TELEGRAM_ADMIN_USERNAME+'?text='+encodeURIComponent(buildOrderText(order));var isBebas=false;for(var j=0;j<order.items.length;j++){var ppj=products[order.items[j].key];if(ppj&&ppj.isCustom){isBebas=true;break;}}var uploadWrap=$('bebasUploadWrap');if(isBebas){bebasOrderId=order.id;bebasAvailable=true;var codeEl=$('bebasOrderCode');if(codeEl)codeEl.textContent=order.id;if(uploadWrap)uploadWrap.style.display='block';}else if(uploadWrap){uploadWrap.style.display='none';}cart=[];updateCartBadge();renderCart();try{localStorage.removeItem('hs_active_order');localStorage.removeItem('hs_incoming_ref');}catch(e){}showPage('page-success');showToast('Pembayaran dikonfirmasi admin.');setTimeout(updateDrawerUser,800);activeOrder=null;stopPolling();}
function onOrderRejected(order){$('rej-nama').textContent=order.name;$('rej-orderid').textContent=order.id;$('rej-produk').textContent=order.itemsText;$('rej-price').textContent=formatRp(order.total);try{localStorage.removeItem('hs_active_order');}catch(e){}showPage('page-rejected');showToast('Pesanan ditolak');activeOrder=null;stopPolling();}
async function checkOrderStatusManual(){
  if(!activeOrder||!activeOrder.orderUuid){showToast('Tidak ada pesanan aktif');return;}
  try{var result=await supabaseClient.from('orders').select('id,order_number,status,admin_note,total').eq('id',activeOrder.orderUuid).maybeSingle();
    if(result.error)throw result.error;if(!result.data){showToast('Pesanan tidak ditemukan');return;}
    var status=result.data.status;activeOrder.status=status;
    if(['paid','processing','completed'].indexOf(status)>-1){stopPolling();setOrderStatus(activeOrder.id,'confirmed');lastDecision='confirmed';onOrderConfirmed(activeOrder);}
    else if(['cancelled','refunded'].indexOf(status)>-1){stopPolling();setOrderStatus(activeOrder.id,'rejected');lastDecision='rejected';onOrderRejected(activeOrder);}
    else showToast('Pesanan masih menunggu konfirmasi admin');
  }catch(err){console.error(err);showToast('Gagal memeriksa status pesanan');}
}
function resumePendingOrder(){var raw=null;try{raw=localStorage.getItem('hs_active_order');}catch(e){return;}if(!raw)return;var o=null;try{o=JSON.parse(raw);}catch(e){return;}if(!o||!o.orderUuid||!o.id)return;if(Date.now()-o.time>6*60*60*1000){try{localStorage.removeItem('hs_active_order');}catch(e){}return;}activeOrder=o;lastDecision=null;startPolling(o.orderUuid);}

function initBebasRequest(){
  var dropZone=$('dropZone'),fileInput=$('fileInput'),filePreview=$('filePreview'),filePreviewImg=$('filePreviewImg');
  var fileNameEl=$('fileName'),fileSizeEl=$('fileSize'),btnRemoveFile=$('btnRemoveFile'),btnSendRequest=$('btnSendRequest'),notesInput=$('bebasNotes');
  if(!dropZone||!fileInput||!btnSendRequest)return;
  dropZone.addEventListener('click',function(e){if(e.target.closest('button'))return;fileInput.click();});
  dropZone.addEventListener('keydown',function(e){if(e.key==='Enter'||e.key===' '){e.preventDefault();fileInput.click();}});
  dropZone.addEventListener('dragover',function(e){e.preventDefault();dropZone.classList.add('drag-over');});
  dropZone.addEventListener('dragleave',function(){dropZone.classList.remove('drag-over');});
  dropZone.addEventListener('drop',function(e){e.preventDefault();dropZone.classList.remove('drag-over');var f=e.dataTransfer&&e.dataTransfer.files&&e.dataTransfer.files[0];if(f)handleBebasFile(f);});
  fileInput.addEventListener('change',function(){if(fileInput.files&&fileInput.files.length)handleBebasFile(fileInput.files[0]);});
  btnRemoveFile.addEventListener('click',function(e){e.stopPropagation();clearBebasFile();});
  if(notesInput)notesInput.addEventListener('input',function(){bebasNotes=notesInput.value.trim();});
  btnSendRequest.addEventListener('click',submitBebasRequest);
  function handleBebasFile(file){
    if(!file)return;
    if(['image/jpeg','image/png','image/webp'].indexOf(file.type)<0){showBebasStatus('Gunakan gambar JPG, PNG, atau WEBP.','err');return;}
    if(file.size>5*1024*1024){showBebasStatus('Ukuran gambar maksimal 5 MB.','err');return;}
    bebasFile=file;bebasSent=false;fileNameEl.textContent=file.name;fileSizeEl.textContent=formatFileSize(file.size);
    var reader=new FileReader();reader.onload=function(e){filePreviewImg.src=e.target.result;};reader.readAsDataURL(file);
    filePreview.style.display='flex';dropZone.style.display='none';showBebasStatus('','');
  }
  function clearBebasFile(){bebasFile=null;bebasSent=false;fileInput.value='';filePreview.style.display='none';dropZone.style.display='block';btnSendRequest.disabled=false;showBebasStatus('','');}
  window.resetBebasForm=clearBebasFile;
  async function submitBebasRequest(){
    if(bebasSent)return;
    if(!bebasFile){showBebasStatus('Pilih gambar referensi terlebih dahulu.','err');return;}
    btnSendRequest.disabled=true;showBebasStatus('Mengirim request ke admin…','');
    try{
      if(!supabaseClient||!supabaseUser)await initSupabaseAuth();
      if(!chatThread)await initChat();
      if(!chatThread)throw new Error('Ruang chat belum siap. Coba buka chat lalu kirim ulang.');
      var ext=bebasFile.type==='image/png'?'png':(bebasFile.type==='image/webp'?'webp':'jpg');
      var path=supabaseUser.id+'/'+chatThread.id+'/request-'+crypto.randomUUID()+'.'+ext;
      var uploaded=await supabaseClient.storage.from('chat-attachments').upload(path,bebasFile,{contentType:bebasFile.type,upsert:false});
      if(uploaded.error)throw uploaded.error;
      var note=(bebasNotes||'Tidak ada catatan tambahan.').slice(0,500);
      var body=''+ico('edit')+' REQUEST BEBAS HOLOSTORE\n\nSaya mengirim gambar referensi untuk request custom.\nCatatan: '+note;
      var inserted=await supabaseClient.from('chat_messages').insert({thread_id:chatThread.id,user_id:supabaseUser.id,sender:'customer',body:body,image_path:path});
      if(inserted.error)throw inserted.error;
      bebasSent=true;showBebasStatus('Request berhasil dikirim ke admin melalui chat. Pantau balasan di menu Chat.','ok');
      bebasFile=null;fileInput.value='';filePreview.style.display='none';dropZone.style.display='block';if(notesInput)notesInput.value='';bebasNotes='';
      await loadChatMessages();
    }catch(err){console.error('Custom request:',err);showBebasStatus('Request belum terkirim: '+(err.message||'kesalahan jaringan')+'. Coba lagi.','err');}
    finally{btnSendRequest.disabled=false;}
  }
  function showBebasStatus(msg,cls){var el=$('brStatus');if(!el)return;if(!msg){el.classList.remove('show');el.textContent='';return;}el.textContent=msg;el.className='br-status show '+(cls||'');}
}

async function initFreeCenter(){if(!supabaseClient)return;var r=await supabaseClient.from('free_items').select('id,title,image_url,link_url,created_at').eq('is_active',true).order('created_at',{ascending:false}).limit(100);if(r.error){console.warn('Free center:',r.error);return;}freeItems=(r.data||[]).map(function(x){return {_id:x.id,title:x.title,image:x.image_url,link:x.link_url,addedAt:new Date(x.created_at).getTime()};});renderFreeCenter();}
function renderFreeCenter(){var list=$('freeList');if(!list)return;if(freeItems.length===0){list.innerHTML='<div class="free-empty" style="grid-column:1/-1;"><div class="free-empty-icon">'+ico('gift')+'</div><div class="free-empty-title">BELUM ADA ITEM GRATIS</div></div>';return;}var html='';for(var i=0;i<freeItems.length;i++){var it=freeItems[i];var t=it.addedAt?timeAgo(it.addedAt):'';var img=it.image&&/^https:\/\//i.test(it.image)?'<img src="'+escHtml(it.image)+'" alt="" loading="lazy" referrerpolicy="no-referrer">':'<div style="width:100%;height:100%;display:flex;align-items:center;justify-content:center;font-size:50px;background:var(--surface);">'+ico('gift')+'</div>';var safeLink='';try{var u=new URL(it.link);if(u.protocol==='https:')safeLink=u.href;}catch(e){}html+='<div class="free-card"><div class="free-img-wrap">'+img+'<div class="free-badge">✦ GRATIS</div></div><div class="free-body"><div class="free-title">'+escHtml(it.title)+'</div><div class="free-time">'+t+'</div>'+(safeLink?'<a class="free-link-btn" href="'+escHtml(safeLink)+'" target="_blank" rel="noopener noreferrer">AMBIL SEKARANG</a>':'<span class="free-link-btn">LINK TIDAK TERSEDIA</span>')+'</div></div>';}list.innerHTML=html;}

function toggleWishlist(key){var idx=wishlist.indexOf(key);if(idx>-1){wishlist.splice(idx,1);showToast('Dihapus dari wishlist');}else{wishlist.push(key);showToast('Ditambah ke wishlist');}try{localStorage.setItem('hs_wishlist',JSON.stringify(wishlist));}catch(e){}renderProductsGrid();}
function updateWishlistBadges(){var b=$('wishlistBadge');if(b){b.textContent=wishlist.length;b.style.display=wishlist.length>0?'inline-block':'none';}}
function renderWishlist(){var grid=$('wishlistGrid');if(!grid)return;if(wishlist.length===0){grid.innerHTML='<div class="cart-empty" style="grid-column:1/-1;"><div class="cart-empty-icon">'+ico('heart')+'</div><div class="cart-empty-title">WISHLIST KOSONG</div></div>';return;}var arr=[];for(var i=0;i<wishlist.length;i++){var p=products[wishlist[i]];if(p)arr.push(p);}var html='';for(var j=0;j<arr.length;j++){var p2=arr[j],key=p2.key;var hasImage=!!(p2.image&&String(p2.image).trim());var iconClass='product-icon'+(hasImage?'':' empty');var iconHtml=hasImage?'<img src="'+escHtml(p2.image)+'" alt="">':'';var priceDisplay=p2.price||formatRp(p2.priceNum||0);var shortDesc=p2.descShort||stripHtml(p2.desc||'').slice(0,90);html+='<div class="product-card" style="position:relative;"><button class="wishlist-btn active" data-wish="'+escHtml(key)+'" type="button" aria-label="Wishlist">'+ico('heart','fill')+'</button><div class="product-card-body" data-detail="'+escHtml(key)+'"><div class="'+iconClass+'">'+iconHtml+'</div><h3 class="product-name">'+escHtml(p2.name)+'</h3><p class="product-desc">'+escHtml(shortDesc)+'</p><div class="product-meta"><span class="product-tag">'+escHtml(p2.tag||'PRODUK')+'</span><span class="product-price">Rp '+escHtml(priceDisplay)+'</span></div></div><div class="product-actions"><button class="btn-card btn-card-detail" data-detail="'+escHtml(key)+'">DETAIL</button><button class="btn-card btn-card-cart" data-cart="'+escHtml(key)+'">+ KERANJANG</button></div></div>';}grid.innerHTML=html;grid.querySelectorAll('[data-wish]').forEach(function(btn){btn.addEventListener('click',function(e){e.preventDefault();e.stopPropagation();toggleWishlist(btn.getAttribute('data-wish'));});});grid.querySelectorAll('[data-cart]').forEach(function(btn){btn.addEventListener('click',function(e){e.preventDefault();e.stopPropagation();addToCart(btn.getAttribute('data-cart'));});});}

async function searchOrderStatus(){
  var oid=($('searchOrderId').value||'').trim().toUpperCase();var em=($('searchOrderEmail').value||'').trim().toLowerCase();
  if(!oid||!em){showToast('Isi kode pesanan dan email');return;}
  var box=$('searchResult');box.innerHTML='<div style="text-align:center;padding:30px;">'+ico('refresh')+' Mencari...</div>';
  try{if(!supabaseClient||!supabaseReady)await initSupabaseAuth();
    var r=await supabaseClient.from('orders').select('id,order_number,buyer_name,buyer_email,status,total,created_at').eq('order_number',oid).eq('buyer_email',em).maybeSingle();
    if(r.error)throw r.error;if(!r.data){box.innerHTML='<div class="cart-empty"><div class="cart-empty-icon">'+ico('search')+'</div><div class="cart-empty-title">PESANAN TIDAK DITEMUKAN</div><div class="cart-empty-desc">Pastikan akun dan email yang digunakan sama.</div></div>';return;}
    var o=r.data;var status=['paid','processing','completed'].includes(o.status)?'DIKONFIRMASI':(['cancelled','refunded'].includes(o.status)?'DITOLAK':'MENUNGGU');
    var badge=status==='MENUNGGU'?ico('clock')+' MENUNGGU':(status==='DIKONFIRMASI'?ico('ok')+' DIKONFIRMASI':ico('ban')+' DITOLAK');
    box.innerHTML='<div class="history-item"><div class="history-item-header"><div class="history-item-id">'+escHtml(o.order_number)+'</div><span>'+badge+'</span></div><div class="history-item-body"><div class="detail-line"><span>Nama:</span><strong>'+escHtml(o.buyer_name||'-')+'</strong></div><div class="detail-line"><span>Total:</span><strong>Rp '+formatRp(o.total)+'</strong></div><div class="detail-line"><span>Status:</span><strong>'+status+'</strong></div></div></div>';
  }catch(err){console.error(err);box.innerHTML='<div class="cart-empty"><div class="cart-empty-title">GAGAL MEMERIKSA PESANAN</div></div>';}
}

function addToHistory(order){var hist=[];try{hist=JSON.parse(localStorage.getItem('hs_history')||'[]');}catch(e){hist=[];}for(var i=0;i<hist.length;i++)if(hist[i].id===order.id)return;hist.unshift({id:order.id,name:order.name,email:order.email,itemsText:order.itemsText,total:order.total,method:order.method,time:order.time});if(hist.length>50)hist=hist.slice(0,50);try{localStorage.setItem('hs_history',JSON.stringify(hist));}catch(e){}}
function renderHistory(){var list=$('historyList');if(!list)return;var hist=[];try{hist=JSON.parse(localStorage.getItem('hs_history')||'[]');}catch(e){hist=[];}if(hist.length===0){list.innerHTML='<div class="cart-empty"><div class="cart-empty-icon">'+ico('list')+'</div><div class="cart-empty-title">BELUM ADA RIWAYAT</div></div>';return;}var html='';for(var h0=0;h0<hist.length;h0++){var hi=hist[h0];html+='<div class="history-item"><div class="history-item-header"><div class="history-item-id">'+escHtml(hi.id)+'</div></div><div class="history-item-body"><div class="detail-line"><span>Produk:</span><strong>'+escHtml(hi.itemsText)+'</strong></div><div class="detail-line"><span>Total:</span><strong>Rp '+formatRp(hi.total)+'</strong></div></div></div>';}list.innerHTML=html;}

function fmtChatTime(ts){if(!ts)return '';var d=new Date(ts);return d.getHours().toString().padStart(2,'0')+':'+d.getMinutes().toString().padStart(2,'0');}
function compressChatImage(file){return new Promise(function(resolve,reject){var reader=new FileReader();reader.onload=function(e){var img=new Image();img.onload=function(){var w=img.width,h=img.height,maxDim=CHAT_IMG_MAX_DIM;if(w>h&&w>maxDim){h=h*maxDim/w;w=maxDim;}else if(h>maxDim){w=w*maxDim/h;h=maxDim;}var canvas=document.createElement('canvas');canvas.width=Math.round(w);canvas.height=Math.round(h);var ctx=canvas.getContext('2d');ctx.fillStyle='#fff';ctx.fillRect(0,0,canvas.width,canvas.height);ctx.drawImage(img,0,0,canvas.width,canvas.height);try{resolve(canvas.toDataURL('image/jpeg',CHAT_IMG_QUALITY));}catch(err){reject(err);}};img.onerror=function(){reject(new Error('Gagal membaca gambar'));};img.src=e.target.result;};reader.onerror=function(){reject(new Error('Gagal membaca file'));};reader.readAsDataURL(file);});}
function dataUrlSizeBytes(d){try{return Math.floor(((d.split(',')[1]||'').length)*0.75);}catch(e){return 0;}}
function setChatPreview(d,n,s){chatPendingImage={dataUrl:d,name:n,size:s};$('chatPreviewImg').src=d;$('chatPreviewInfo').textContent=''+n+' • '+formatFileSize(s);$('chatPreview').classList.add('show');}
function clearChatPreview(){chatPendingImage=null;$('chatPreview').classList.remove('show');$('chatPreviewImg').src='';$('chatFileInput').value='';}
async function loadChatMessages(){
  if(!supabaseClient||!chatThread)return;
  var r=await supabaseClient.from('chat_messages').select('id,thread_id,user_id,sender,body,image_path,created_at').eq('thread_id',chatThread.id).order('created_at',{ascending:true}).limit(200);
  if(r.error)throw r.error;
  chatMessages=await Promise.all((r.data||[]).map(async function(m){var image='';if(m.image_path){var signed=await supabaseClient.storage.from('chat-attachments').createSignedUrl(m.image_path,3600);if(!signed.error&&signed.data)image=signed.data.signedUrl;}return {_id:m.id,from:m.sender==='admin'?'admin':'user',text:m.body,time:new Date(m.created_at).getTime(),image:image};}));
  renderChatMessages();
  var lastAdmin=null;for(var i=chatMessages.length-1;i>=0;i--){if(chatMessages[i].from==='admin'){lastAdmin=chatMessages[i];break;}}
  if(lastAdmin&&lastAdmin._id!==lastSeenAdminMsgId){if(lastSeenAdminMsgId!==null)showAdminChatNotif(lastAdmin);lastSeenAdminMsgId=lastAdmin._id;try{localStorage.setItem('hs_last_admin_msg',lastSeenAdminMsgId);}catch(e){}}
}
async function initChat(){
  if(!supabaseClient||!supabaseUser)return null;
  if(chatThread)return chatThread;
  if(chatInitPromise)return chatInitPromise;
  chatInitPromise=(async function(){
    try{
      var found=await supabaseClient.from('chat_threads').select('id,user_id,display_name,unread_user').eq('user_id',supabaseUser.id).maybeSingle();
      if(found.error)throw found.error;
      if(found.data)chatThread=found.data;
      else{
        var created=await supabaseClient.from('chat_threads').insert({user_id:supabaseUser.id,display_name:userName||'Pelanggan'}).select('id,user_id,display_name,unread_user').single();
        if(created.error)throw created.error;
        chatThread=created.data;
      }
      await loadChatMessages();
      chatUnread=Number(chatThread.unread_user)||0;updateChatBadges(chatUnread);
      if(chatChannel)supabaseClient.removeChannel(chatChannel);
      chatChannel=supabaseClient.channel('holo-chat-'+chatThread.id)
        .on('postgres_changes',{event:'INSERT',schema:'public',table:'chat_messages',filter:'thread_id=eq.'+chatThread.id},function(){loadChatMessages().catch(function(e){console.error('Chat realtime refresh:',e);showToast('Pesan baru belum termuat. Coba buka ulang chat.');});})
        .subscribe(function(status){if(status==='CHANNEL_ERROR'||status==='TIMED_OUT'){console.error('Customer chat realtime:',status);showToast('Koneksi chat terputus. Periksa internet lalu buka ulang chat.');}});
      return chatThread;
    }catch(e){console.error('Chat init:',e);showToast('Chat belum dapat dihubungkan.');return null;}
  })();
  try{return await chatInitPromise;}finally{chatInitPromise=null;}
}
function updateChatBadges(v){var dm=$('chatMenuBadge');if(dm){dm.textContent=v;dm.style.display=v>0?'inline-block':'none';}var fab=$('chatFab');var fb=$('chatFabBadge');if(fab&&fb){fb.textContent=v;if(v>0)fab.classList.add('has-badge');else fab.classList.remove('has-badge');}}
function showAdminChatNotif(msg){if($('page-chat')&&$('page-chat').classList.contains('active'))return;var preview=msg.text||(msg.image?'Foto':'');if(preview.length>80)preview=preview.slice(0,80)+'...';var pop=document.createElement('div');pop.id='adminPopNotif';pop.innerHTML='<div style="display:flex;align-items:flex-start;gap:12px;"><div style="width:44px;height:44px;border-radius:12px;background:linear-gradient(135deg,#10b981,#059669);display:flex;align-items:center;justify-content:center;font-size:20px;flex-shrink:0;color:#fff">'+ico('chat')+'</div><div style="flex:1;min-width:0;"><div style="font-size:13px;font-weight:800;color:#ecfdf5;margin-bottom:3px;">Admin HologramStore</div><div style="font-size:12.5px;color:#a7c9b8;line-height:1.5;word-wrap:break-word;">'+escHtml(preview)+'</div><div style="font-size:11px;color:#6ee7b7;margin-top:6px;font-weight:700;">Klik untuk balas →</div></div><button id="adminPopClose" style="background:transparent;border:none;color:#5f8a75;font-size:16px;cursor:pointer;padding:0 4px;flex-shrink:0;">'+ico('x')+'</button></div>';pop.style.cssText='position:fixed;top:16px;left:14px;right:14px;max-width:420px;margin:0 auto;background:linear-gradient(145deg,#0c1f15,#112b1e);border:1px solid rgba(52,211,153,0.4);border-left:4px solid #10b981;border-radius:14px;padding:14px 16px;z-index:99998;box-shadow:0 20px 50px -10px rgba(0,0,0,.8);transform:translateY(-150%);opacity:0;transition:transform .45s cubic-bezier(.34,1.56,.64,1),opacity .3s ease;cursor:pointer;';var old=document.getElementById('adminPopNotif');if(old)old.remove();document.body.appendChild(pop);setTimeout(function(){pop.style.transform='translateY(0)';pop.style.opacity='1';},50);pop.onclick=function(e){if(e.target.id==='adminPopClose')return;openChatPage();pop.style.transform='translateY(-150%)';pop.style.opacity='0';setTimeout(function(){pop.remove();},400);};setTimeout(function(){var cl=document.getElementById('adminPopClose');if(cl)cl.onclick=function(ev){ev.stopPropagation();pop.style.transform='translateY(-150%)';pop.style.opacity='0';setTimeout(function(){pop.remove();},400);};},60);setTimeout(function(){if(document.getElementById('adminPopNotif')===pop){pop.style.transform='translateY(-150%)';pop.style.opacity='0';setTimeout(function(){if(pop.parentNode)pop.remove();},400);}},8000);if(navigator.vibrate){try{navigator.vibrate([100,50,100]);}catch(e){}}try{var ctx=new (window.AudioContext||window.webkitAudioContext)();var now=ctx.currentTime;[880,1320].forEach(function(f,i){var o=ctx.createOscillator(),g=ctx.createGain();o.type='sine';o.frequency.value=f;g.gain.setValueAtTime(0.12,now+i*0.15);g.gain.exponentialRampToValueAtTime(0.001,now+i*0.15+0.3);o.connect(g);g.connect(ctx.destination);o.start(now+i*0.15);o.stop(now+i*0.15+0.3);});}catch(e){}}
function renderChatMessages(){var box=$('chatBody');if(!box)return;var html='';if(chatMessages.length===0){html='<div class="chat-welcome"><div class="chat-welcome-icon">'+ico('chat')+'</div><div class="chat-welcome-title">Halo! Ada yang bisa dibantu?</div><div class="chat-welcome-desc">Tanya produk, kirim testimoni, atau konsultasi bebas disini.</div></div>';}else{for(var i=0;i<chatMessages.length;i++){var m=chatMessages[i];var cls=m.from==='admin'?'chat-msg admin':'chat-msg user';html+='<div class="'+cls+'"><div class="chat-bubble'+(m.image?' has-image':'')+'">';if(m.image)html+='<img class="chat-bubble-img" src="'+escHtml(m.image)+'" alt="foto" data-lightbox="1">';if(m.text)html+='<div class="chat-bubble-text">'+escHtml(m.text)+'</div>';html+='</div><div class="chat-time">'+fmtChatTime(m.time)+'</div></div>';}}box.innerHTML=html;box.scrollTop=box.scrollHeight;box.querySelectorAll('[data-lightbox]').forEach(function(img){img.onclick=function(){openLightbox(img.src);};});}
async function sendChatMessage(){
  var input=$('chatInput'),body=(input.value||'').trim(),imagePath=null;
  if(!supabaseUser){showAuthModal('login');return;}
  if(!supabaseClient)await initSupabaseAuth();
  if(!chatThread){var ready=await initChat();if(!ready){showToast('Ruang chat belum siap. Coba buka ulang Chat.');return;}}
  if(!body&&!chatPendingImage)return;
  if(body.length>3000){showToast('Pesan maksimal 3.000 karakter');return;}
  var sendBtn=$('chatSendBtn');if(sendBtn)sendBtn.disabled=true;
  try{
    if(chatPendingImage){
      $('chatUploading').classList.add('show');
      var blob=await (await fetch(chatPendingImage.dataUrl)).blob();
      var ext=blob.type==='image/webp'?'webp':'jpg';
      imagePath=supabaseUser.id+'/'+chatThread.id+'/'+crypto.randomUUID()+'.'+ext;
      var up=await supabaseClient.storage.from('chat-attachments').upload(imagePath,blob,{contentType:blob.type||'image/jpeg',upsert:false});
      if(up.error)throw up.error;
    }
    var inserted=await supabaseClient.from('chat_messages').insert({thread_id:chatThread.id,user_id:supabaseUser.id,sender:'customer',body:body,image_path:imagePath});
    if(inserted.error)throw inserted.error;
    input.value='';input.style.height='auto';clearChatPreview();$('chatUploading').classList.remove('show');
    await loadChatMessages();
  }catch(e){
    console.error('Chat send:',e);
    $('chatUploading').classList.remove('show');
    showToast('Pesan gagal dikirim: '+(e.message||'periksa koneksi dan coba lagi.'));
  }finally{if(sendBtn)sendBtn.disabled=false;}
}
async function openChatPage(){
  if(!supabaseUser){showAuthModal('login');return;}
  showPage('page-chat');
  var box=$('chatBody');
  if(box)box.innerHTML='<div class="chat-state"><span class="chat-state-spinner"></span><strong>Menghubungkan chat...</strong><small>Menyiapkan percakapan dengan admin</small></div>';
  try{
    if(!supabaseClient)await initSupabaseAuth();
    if(!supabaseUser)throw new Error('Sesi login berakhir. Silakan masuk kembali.');
    var thread=await initChat();
    if(!thread)throw new Error('Ruang chat belum berhasil dibuat. Periksa koneksi lalu coba lagi.');
    await loadChatMessages();
    var read=await supabaseClient.from('chat_threads').update({unread_user:0}).eq('id',thread.id);
    if(read.error)console.warn('Chat read status:',read.error);
    chatUnread=0;updateChatBadges(0);
    if(box)box.scrollTop=box.scrollHeight;
    setTimeout(function(){var inp=$('chatInput');if(inp){try{inp.focus();}catch(e){}}},120);
  }catch(err){
    console.error('Open chat:',err);
    if(box){
      box.innerHTML='<div class="chat-state chat-state-error"><strong>Chat belum dapat dibuka</strong><small>'+escHtml(err.message||'Terjadi masalah koneksi.')+'</small><button type="button" class="chat-retry-btn" id="chatRetryBtn">COBA LAGI</button></div>';
      var retry=$('chatRetryBtn');if(retry)retry.addEventListener('click',openChatPage);
    }
  }
}
function openLightbox(src){var lb=$('lightbox');if(!lb)return;$('lightboxImg').src=src;lb.classList.add('show');}
function closeLightbox(){var lb=$('lightbox');if(!lb)return;lb.classList.remove('show');setTimeout(function(){$('lightboxImg').src='';},200);}

async function init(){
  $('app').classList.remove('hidden');
  try{initTestimonialsData();}catch(e){}
  var bootSupabase=function(){initSupabaseAuth().then(function(){checkMaintenance();initBroadcastsListener();initFreeCenter();initVouchers();}).catch(function(e){console.warn('Supabase init:',e);});};
  requestAnimationFrame(function(){setTimeout(bootSupabase,0);});
  
  $('customerAuthForm').addEventListener('submit',submitCustomerAuth);
  $('authSwitch').addEventListener('click',function(){showAuthModal(authMode==='login'?'signup':'login');});
  $('authClose').addEventListener('click',function(){hideAuthModal();});
  $('authOverlay').addEventListener('click',function(e){if(e.target===this)hideAuthModal();});
  if($('logoHome'))$('logoHome').addEventListener('click',function(){showPage('page-home');});
  $('cartBtn').addEventListener('click',function(){renderCart();showPage('page-cart');});
  $('notifBtn').addEventListener('click',openNotifPage);
  $('menuBtn').addEventListener('click',openDrawer);
  $('drawerClose').addEventListener('click',closeDrawer);
  $('menuOverlay').addEventListener('click',closeDrawer);
  document.querySelectorAll('[data-menu]').forEach(function(item){
    item.addEventListener('click',function(){
      var menu=item.getAttribute('data-menu');closeDrawer();
      if(menu==='home')showPage('page-home');
      else if(menu==='notifs')openNotifPage();
      else if(menu==='chat')openChatPage();
      else if(menu==='referral'){if(!supabaseUser){showAuthModal('login');return;}loadMyReferralInfo();initReferralShare();showPage('page-referral');}
      else if(menu==='testimoni'){renderLeaderboard();showPage('page-testimoni');}
      else if(menu==='free'){renderFreeCenter();showPage('page-freecenter');}
      else if(menu==='cart'){renderCart();showPage('page-cart');}
      else if(menu==='cekhorder'){showPage('page-cekhorder');}
      else if(menu==='history'){renderHistory();showPage('page-history');}
      else if(menu==='wishlist'){renderWishlist();showPage('page-wishlist');}
    });
  });
  $('btnGoUpload').addEventListener('click',function(){showPage('page-bebasrequest');});
  $('backFromProduct').addEventListener('click',function(e){e.preventDefault();showPage(previousPage);});
  $('backFromCart').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromTesti').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromBebas').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromChat').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromNotifs').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('btnContinueShopping').addEventListener('click',function(){showPage('page-home');});
  $('backFromFree').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromHistory').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromWishlist').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromCekOrder').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromReferral').addEventListener('click',function(e){e.preventDefault();showPage('page-home');});
  $('backFromPayment').addEventListener('click',function(){showPage('page-home');});
  $('btnAddCartDetail').addEventListener('click',function(){addToCart(currentProductKey);});
  $('btnOrderNow').addEventListener('click',function(){var p=products[currentProductKey];if(!p)return;setupPayment([{key:currentProductKey,qty:1}],p.priceNum||0);});
  $('btnCheckout').addEventListener('click',function(){if(cart.length===0){showToast('Keranjang kosong!');return;}var tp=0,items=[];for(var i=0;i<cart.length;i++){var p=products[cart[i].key];if(!p)continue;tp+=(p.priceNum||0)*cart[i].qty;items.push({key:cart[i].key,qty:cart[i].qty});}setupPayment(items,tp);});
  document.querySelectorAll('.payment-item').forEach(function(item){item.addEventListener('click',function(){document.querySelectorAll('.payment-item').forEach(function(el){el.classList.remove('active');});item.classList.add('active');selectedPayment=item.getAttribute('data-pm');selectedNumber=item.getAttribute('data-number');$('payDetailBox').classList.add('show');$('payDetailTitle').textContent='Nomor Tujuan Transfer '+selectedPayment;$('payNumber').textContent=selectedNumber;});});
  $('btnCopy').addEventListener('click',function(e){e.preventDefault();if(!selectedNumber)return;copyToClipboard(selectedNumber);showToast('✓ Nomor disalin!');});
  $('btnSuccess').addEventListener('click',function(){
    if(!selectedPayment){showToast('Pilih metode dulu!');return;}
    if(!proofFile){showToast('Upload bukti!');return;}
    var emailVal=($('buyerEmail')?$('buyerEmail').value.trim():'');
    if(!supabaseUser||supabaseUser.is_anonymous){pendingCheckout={items:checkoutItems.slice(),total:updatePayTotals().total};showAuthModal('login');return;}
    if(!emailVal||emailVal.toLowerCase()!==(supabaseUser.email||'').toLowerCase()){showToast('Gunakan email akun yang sedang login.');return;}
    var totals=updatePayTotals();
    var productNames=[];
    for(var i=0;i<checkoutItems.length;i++){var p=products[checkoutItems[i].key];if(!p)continue;productNames.push(p.name+(checkoutItems[i].qty>1?' (x'+checkoutItems[i].qty+')':''));}
    var order={id:genOrderId(),name:userName,email:emailVal,items:checkoutItems.slice(),itemsText:productNames.join(', '),method:selectedPayment,number:selectedNumber,total:totals.total,totalText:formatRp(totals.total),subtotal:totals.subtotal,discount:totals.discount,voucherCode:appliedVoucher?appliedVoucher.code:null,referralCode:appliedReferral||null,referralDiscount:totals.referral||0,balanceUsed:totals.balance||0,status:'pending',time:Date.now()};
    var localProof=proofFile;
    renderPendingPage(order);
    showPage('page-pending');
    showToast('Mengirim pesanan...');
    createOrder(order,localProof);
  });
  $('btnCheckStatus').addEventListener('click',checkOrderStatusManual);
  $('backFromRejected').addEventListener('click',function(){showPage('page-home');});
  $('backToHome').addEventListener('click',function(){cart=[];updateCartBadge();renderCart();var uw=$('bebasUploadWrap');if(uw)uw.style.display='none';showPage('page-home');});
  updateCartBadge();
  $('chatSendBtn').addEventListener('click',sendChatMessage);
  var ci=$('chatInput');
  if(ci){ci.addEventListener('keydown',function(e){if(e.key==='Enter'&&!e.shiftKey){e.preventDefault();sendChatMessage();}});ci.addEventListener('input',function(){ci.style.height='auto';ci.style.height=Math.min(100,ci.scrollHeight)+'px';});}
  $('chatFab').addEventListener('click',openChatPage);
  $('chatAttachBtn').addEventListener('click',function(){ $('chatFileInput').click(); });
  $('chatFileInput').addEventListener('change',function(){var f=this.files&&this.files[0];if(!f)return;if(!f.type||f.type.indexOf('image/')!==0){showToast('Hanya foto!');this.value='';return;}if(f.size>8*1024*1024){showToast('Max 8MB');this.value='';return;}showToast('Memproses...');compressChatImage(f).then(function(d){setChatPreview(d,f.name,dataUrlSizeBytes(d));}).catch(function(){showToast('Gagal');});});
  $('chatPreviewRemove').addEventListener('click',function(e){e.preventDefault();clearChatPreview();});
  $('lightboxClose').addEventListener('click',closeLightbox);
  $('lightbox').addEventListener('click',function(e){if(e.target===this)closeLightbox();});
  document.addEventListener('keydown',function(e){if(e.key==='Escape')closeLightbox();});
  var vBtn=$('voucherBtn');if(vBtn)vBtn.addEventListener('click',function(){var code=$('voucherInput').value.trim().toUpperCase();if(!code){showVoucherInfo('Masukkan kode!','err');return;}var v=VOUCHERS[code];if(!v){showVoucherInfo('Kode tidak valid','err');return;}var hasProduct=false;for(var vi=0;vi<checkoutItems.length;vi++)if(checkoutItems[vi].key===v.productKey){hasProduct=true;break;}if(!hasProduct){showVoucherInfo('Voucher tidak berlaku','err');return;}appliedVoucher=v;$('voucherInput').disabled=true;$('voucherBtn').disabled=true;$('voucherBtn').textContent='✓';showVoucherInfo('✓ Voucher aktif!','ok');updatePayTotals();showToast('Voucher dipakai!');});
  var vInp=$('voucherInput');if(vInp)vInp.addEventListener('keydown',function(e){if(e.key==='Enter'){e.preventDefault();if(vBtn)vBtn.click();}});
  (function initProofUpload(){var dropZone=$('proofDropZone'),fileInput=$('proofFileInput');var preview=$('proofFilePreview'),previewImg=$('proofPreviewImg');var nameEl=$('proofFileName'),sizeEl=$('proofFileSize');var removeBtn=$('btnRemoveProof');if(!dropZone||!fileInput)return;function handleProofFile(file){if(!file)return;if(!file.type||file.type.indexOf('image/')!==0){showToast('Hanya FOTO!');return;}if(file.size>5*1024*1024){showToast('Max 5MB!');return;}proofFile=file;nameEl.textContent=file.name;sizeEl.textContent=formatFileSize(file.size);var reader=new FileReader();reader.onload=function(e){previewImg.src=e.target.result;};reader.readAsDataURL(file);preview.style.display='flex';dropZone.style.display='none';}function clearProof(){proofFile=null;fileInput.value='';preview.style.display='none';dropZone.style.display='block';}dropZone.addEventListener('click',function(){fileInput.click();});fileInput.addEventListener('change',function(){if(fileInput.files&&fileInput.files.length>0)handleProofFile(fileInput.files[0]);});removeBtn.addEventListener('click',function(e){e.stopPropagation();clearProof();});})();
  var refBtn=$('referralBtn');if(refBtn)refBtn.addEventListener('click',applyReferral);
  var refInp=$('referralInput');if(refInp)refInp.addEventListener('keydown',function(e){if(e.key==='Enter'){e.preventDefault();applyReferral();}});
  $('btnSearchOrder').addEventListener('click',searchOrderStatus);
  updateWishlistBadges();
  try{resumePendingOrder();}catch(e){}
  try{initMusic();}catch(e){}
  try{initBebasRequest();}catch(e){}
  try{initFreeCenter();}catch(e){}
  try{initProducts();}catch(e){}
  try{initVouchers();}catch(e){}
  try{initReferralShare();}catch(e){}
  $('broadcastClose').addEventListener('click',hideNotifPopup);
  $('broadcastDismiss').addEventListener('click',hideNotifPopup);
  $('broadcastOverlay').addEventListener('click',function(e){if(e.target===this)hideNotifPopup();});
}

if(document.readyState==='loading'){document.addEventListener('DOMContentLoaded',init);}else{init();}
