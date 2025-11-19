import { validateEmail, evalEmailSubmit, getCookie } from '/static/scripts/forms2.js';

// document.addEventListener("DOMContentLoaded", () => {
  // Elements
  // const loadingBar = document.getElementById("progress-bar");

  // const redirectUrl = document.querySelector('meta[name="referer"]').getAttribute('content');
  // console.log("REFERER: ", redirectUrl);

  // Function to simulate loading progress
  // const updateProgress = () => {
  //     let progress = 0;
  //     const totalResources = window.performance.getEntriesByType("resource").length;
  //     console.log("TOTAL RESOURCE: ", totalResources);
  //     let loadedResources = 0;

  //     const interval = setInterval(() => {
  //         // Count how many resources are loaded
  //         loadedResources = window.performance.getEntriesByType("resource")
  //             .filter(resource => resource.responseEnd > 0).length;

  //         // Calculate progress as a percentage
  //         progress = (loadedResources / totalResources) * 100;
  //         loadingBar.style.width = progress + "%";

  //         // When everything is loaded, stop the interval
  //         if (progress >= 100) {
  //             clearInterval(interval);
  //         }
  //     }, 10); // Update every 10ms
  // };

  // Start progress update when the page starts loading
  // updateProgress();

  // window.addEventListener("beforeunload", function() {
  //   document.cookie = "seasurfarama=; path=/; expires=Thu, 01 Jan 1970 00:00:00 GMT;";
  // });

  window.addEventListener('load', () => {

    const submitLogin = async (body) => {
      const csrfToken = getCookie("seasurfarama");
      let res = await fetch("/login", {
        redirect: "manual",
        method: "POST",
        headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken },
        body,
      });

      if (res.ok) {
        let body = await res.json();

        if (body.location) {
          window.location = body.location;
        }
      } else {
        // Check the Content-Type header
        const contentType = res.headers.get('Content-Type');

        if (contentType && contentType.includes('application/json')) {
          // If it's JSON, parse it
          let body = await res.json();
          console.log("BODY: ", body);
          document.getElementById('auth-err').textContent = body.error;
        } else if (contentType && contentType.includes('text/')) {
          // If it's text (e.g., plain text, HTML), get the text content
          window.location = "/errors/500";
        }
      }



      // console.log("RES: ", res);
      // if (res.ok) {
      //   let body = await res.json();

      //   if (body.location) {
      //     window.location = body.location;
      //   }
      // } else {
      //   let body = await res.json();
      //   console.log("BODY: ", body);
      //   document.getElementById('auth-err').textContent = body.msg;
      // }
    }

    const email = document.getElementById("email");
    const emailErrs = document.getElementById("err-email");

    email.addEventListener("input", () =>  {
      emailErrs.innerText = validateEmail(email.value);
    });

    const password = document.getElementById("password");
    const mailIcon = document.getElementById("mail-ico");

    const form = document.getElementById("auth-form");
    const filler = document.getElementById("auth-form-filler");


    const submit = document.getElementById("login-submit");
    submit.addEventListener("click", (e) => {
      e.preventDefault();
      const computedStyle = window.getComputedStyle(submit);
      console.log("computed: ", computedStyle.bottom);
      const isValidEmail = evalEmailSubmit(email.value);

      if (computedStyle.bottom == '0px') {
        if (isValidEmail === true) {
          emailErrs.innerText = "";
          password.setAttribute('tabindex', '0');
          submit.innerText = "Login";
          submit.classList.add("send");
          mailIcon.classList.add("hidden");
          filler.classList.remove("none");

          // SetInterval
          let counter = 0;
          const maxExecutions = 40;

          const intervalId = setInterval(() => {
            counter++;

            // filler +5px every 100ms
            let currentHeight = parseInt(filler.style.height || "0", 10);
            filler.style.height = currentHeight + 1 + "px";

            if (counter % 2 === 0) {
              currentHeight = parseInt(form.style.marginBottom || "0", 10);
              form.style.marginBottom = currentHeight - 1 + "px";
            } else {
              currentHeight = parseInt(form.style.marginBottom || "0", 10);
              form.style.marginBottom = currentHeight + 1 + "px";
            }
            
            if (counter >= maxExecutions) {
              submit.classList.add("trans-02");
              clearInterval(intervalId);
            }
          }, 20); // 20ms

          const showPass = document.getElementById("show-pass");
          const showPassIcon = document.getElementById("pass-show-ico");
          const hidePassIcon = document.getElementById("pass-hide-ico");
          showPass.addEventListener("click", () => {
            if (password.type === "password") {
              password.type = "text";
              password.style.setProperty('font-size', '16px', 'important');
              showPassIcon.style.display = "none";
              hidePassIcon.style.display = "block";
            } else {
              password.type = "password";
              password.style.setProperty('font-size', '24px', 'important');
              hidePassIcon.style.display = "none";
              showPassIcon.style.display = "block";
            }
          });

        } else if (isValidEmail === false) {
          emailErrs.innerText = "please enter a valid email."
        } else {
          emailErrs.innerText = isValid; // 320 char limit exceeded.
        }
      } else {
        // Check value of isValid
        if (isValidEmail === true) {
          ;
        } else if (isValidEmail === false) {
          emailErrs.innerText = "please enter a valid email."
        } else {
          emailErrs.innerText = isValid; // 320 char limit exceeded.
        } 

        if (password.value.length >= 1) {
          const body = JSON.stringify({
            email: email.value,
            password: password.value,
          });
          
          // Set Loading Spinner on submit button.
          submit.innerHTML = `<div id="submit-loader" class="submit-loader-black">
            <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
          </div>`;
          submitLogin(body);
          // Remove Loading Spinner
          submit.innerText = "Login";
        }
      }
    });
  });
