import ws from 'k6/ws';
import { check, sleep } from 'k6';

const TOTAL_CHANNELS = 5000; // Matches your created channel range
const BASE_WS_URL = 'ws://127.0.0.1:8080/api/v1/ws/sub';
const TOKEN = "eyJ0eXAiOiJKV1QiLCJhbGciOiJIUzI1NiJ9.eyJzdWIiOjEsImV4cCI6MTc4NzI2NDkxOCwiaWF0IjoxNzg3MjY0MDE4fQ.Kjt3-VbAAcJl-IqoP8--JNRUdffLKcXfQrWUM7slm-4";

export const options = {
    scenarios: {
        websocket_capacity_test: {
            executor: 'ramping-vus',
            startVUs: 0,
            stages: [
                { duration: '5s', target: 1000 }, // Step 1: Ramp to 1,000 connections
                { duration: '1m', target: 1000 }, // Hold 1,000 for 2 mins
                { duration: '1m', target: 2500 }, // Step 2: Ramp to 2,500 connections
                { duration: '1m', target: 2500 }, // Hold 2,500 for 2 mins
                { duration: '1m', target: 5000 }, // Step 3: Ramp to 5,000 connections
                { duration: '1m', target: 5000 }, // Hold 5,000 for 2 mins
                { duration: '30s', target: 0 },   // Ramp down
            ],
            gracefulStop: '10s',
        },
    },
};

export default function () {
    // Map each VU directly to a channel index (0 to 4999)
    const channelIndex = (__VU - 1) % TOTAL_CHANNELS;
    const channel = `test-${channelIndex}`;
    const url = `${BASE_WS_URL}/${channel}`;

    const params = {
        headers: {
            Authorization: `Bearer ${TOKEN}`,
        },
    };

    const res = ws.connect(url, params, function (socket) {
        socket.on('open', function () {
            // Heartbeat every 15s to keep connection alive with minimal CPU strain
            socket.setInterval(function () {
                socket.send(JSON.stringify({ type: 'ping' }));
            }, 15000);
        });

        socket.on('error', function (e) {
            console.log(`[VU ${__VU}] Socket error on ${channel}: ${e.error()}`);
        });

        // Keep connection open for the duration of the VU stage
        // Connection stays alive until k6 ends the VU lifecycle
        let timer = socket.setTimeout(function () {
          socket.close();
          // timer.clearTimeout();
        }, 360000); // 6 minutes timeout
    });

    check(res, {
        'Handshake successful (101)': (r) => r && r.status === 101,
    });

    // Sleep briefly before reconnecting if connection dropped
    sleep(1);
}
// import ws from 'k6/ws';
// import { check, sleep } from 'k6';
// import { Counter, Trend } from 'k6/metrics';

// // مقاييس مخصصة لقياس الأداء والأخطاء
// const messagesReceived = new Counter('pubsub_msgs_received');
// const messagesSent = new Counter('pubsub_msgs_sent');
// const msgLatency = new Trend('pubsub_msg_latency_ms');

// export const options = {
//   scenarios: {
//     pubsub_stress: {
//       executor: 'ramping-vus',
//       startVUs: 100,
//       stages: [
//         { duration: '1m', target: 2000 }, // الصعود إلى 2000 مستخدم
//         { duration: '2m', target: 5000 }, // الوصول إلى 5000 مستخدم متزامن
//         { duration: '2m', target: 5000 }, // الثبات على 5000 مستخدم للاختبار
//         { duration: '30s', target: 0 },   // الهبوط التدريجي
//       ],
//       gracefulRampDown: '30s',
//     },
//   },
//   thresholds: {
//     'pubsub_msg_latency_ms': ['p(95)<100'], // 95% من الرسائل تصل في أقل من 100ms
//     'checks': ['rate>0.99'],                 // نسبة نجاح الاختبارات أكثر من 99%
//   },
// };

// export default function () {
//   const url = 'ws://localhost:8080/api/v1/ws/sub'; // عدّل الرابط والمسار بحسب تطبيقك

//   // توزيع المستخدمين على 50 غرفة (كل غرفة تضم ~100 مستخدم عند الوصول لـ 5000 VUs)
//   const channelId = `room_${__VU % 50}`;

//   // تحديد دور الـ VU: هل هو Publisher أم Subscriber؟
//   // جعل 1 من كل 10 مستخدمين ناشراً (Publisher) والباقي مستمعين (Subscribers)
//   const isPublisher = (__VU % 10 === 0);

//   const res = ws.connect(url, null, function (socket) {
//     socket.on('open', () => {
//       // 1. الإجراء الأولي: الانضمام للقناة
//       const joinPayload = JSON.stringify({
//         action: 'subscribe',
//         channel: channelId,
//       });
//       socket.send(joinPayload);

//       // 2. إذا كان VU ناشراً (Publisher)
//       if (isPublisher) {
//         socket.setInterval(() => {
//           const sendTime = Date.now();
//           const message = JSON.stringify({
//             action: 'publish',
//             channel: channelId,
//             content: `Hello ${channelId}`,
//             sent_at: sendTime,
//           });

//           socket.send(message);
//           messagesSent.add(1);
//         }, 1000); // إرسال رسالة كل ثانية واحدة
//       }
//     });

//     // 3. الاستماع للرسائل المستلمة
//     socket.on('message', (data) => {
//       try {
//         const msg = JSON.parse(data);
//         messagesReceived.add(1);

//         // حساب الـ Latency للرسائل المبثوثة
//         if (msg.sent_at) {
//           const latency = Date.now() - msg.sent_at;
//           msgLatency.add(latency);
//         }
//       } catch (e) {
//         // إذا كانت الرسالة ليست JSON (مثل رسائل ping/pong)
//       }
//     });

//     socket.on('error', (e) => {
//       check(false, { 'websocket error': () => false });
//     });

//     // ابقاء الاتصال مفتوحاً طوال فترة المرحلة (Stage)
//     socket.setTimeout(() => {
//       socket.close();
//     }, 330000); // 5.5 دقائق
//   });

//   check(res, { 'connected successfully': (r) => r && r.status === 101 });
// }
