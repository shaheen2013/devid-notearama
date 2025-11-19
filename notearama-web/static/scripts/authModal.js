import { validateEmail, evalEmailSubmit, checkPasswordStrength, submitNew, submitLogin } from '/static/scripts/forms2.js';

document.addEventListener("DOMContentLoaded", () => {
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

  window.addEventListener("beforeunload", function() {
    document.cookie = "seasurfarama=; path=/; expires=Thu, 01 Jan 1970 00:00:00 GMT;";
  });

  // Once everything is loaded, we hide the loading bar
  window.onload = () => {
      // setTimeout(() => {
      //     document.getElementById("loader").style.display = "none";
      // }, 10); // Optional: Add delay before hiding the bar

      // Add email validation
      const email = document.getElementById("email");
      const emailErrs = document.getElementById("err-email");

      email.addEventListener("input", () =>  {
        emailErrs.innerText = validateEmail(email.value);
      });

      const password = document.getElementById("password");
      const mailIcon = document.getElementById("mail-ico");

      const form = document.getElementById("auth-form");
      const strengthLevel = document.getElementById('strength-level');
      const strengthBar = document.getElementById('strength-bar');
      const strengthText = document.getElementById('strength-text');
      const filler = document.getElementById("auth-form-filler");

      const formType = document.querySelector('meta[name="authform"]').getAttribute('content');

      const submit = document.getElementById("auth-submit");
      submit.addEventListener("click", (e) => {
        e.preventDefault();
        const computedStyle = window.getComputedStyle(submit);
        console.log("computed: ", computedStyle.bottom);
        const isValidEmail = evalEmailSubmit(email.value);

        if (computedStyle.bottom == '0px') {
          if (isValidEmail === true) {
            emailErrs.innerText = "";
            password.setAttribute('tabindex', '0');
            submit.innerText = formType === "signup" ? "Sign Up" : "Login";
            submit.classList.add("send");
            mailIcon.classList.add("hidden");
            setTimeout(() => {
              strengthText.textContent = "Please provide a strong password.";
            }, 800);

            // SetInterval
            let counter = 0;
            const maxExecutions = 40;

            const intervalId = setInterval(() => {
              counter++;

              let currentHeight = parseInt(strengthBar.style.height || "0", 10);  
              strengthBar.style.height = currentHeight + 1 + "px";

              if (counter % 5 === 0) {
              // strength-level 1px every 100ms
                currentHeight = parseInt(strengthLevel.style.height || "0", 10);  
                strengthLevel.style.height = currentHeight + 1 + "px";
              }

              // filler +5px every 100ms
              currentHeight = parseInt(filler.style.height || "0", 10);
              filler.style.height = currentHeight + 1 + "px";

              if (counter % 2 === 0) {
                currentHeight = parseInt(form.style.marginBottom || "0", 10);
                form.style.marginBottom = currentHeight - 1 + "px";
                console.log("added margin");
              } else {
                currentHeight = parseInt(form.style.marginBottom || "0", 10);
                form.style.marginBottom = currentHeight + 1 + "px";
                console.log("added margin");
              }
              
              if (counter >= maxExecutions) {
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

          if (formType === "signup") {
            // Validate password.
            if (strengthText.textContent !== 'Strong') {
              strengthText.textContent = "Please provide a strong password.";
            } else {
              // Submit

              const body = JSON.stringify({
                email: email.value,
                password: password.value,
                referer:  document.querySelector('meta[name="referer"]').getAttribute('content'),
              });

              submitNew(body);
            }
          } else {

            const body = JSON.stringify({
              email: email.value,
              password: password.value,
              referer:  document.querySelector('meta[name="referer"]').getAttribute('content'),
            });
            
            submitLogin(body);
          }
        }
      });

      // Add password check
      if (formType === "signup") {
        password.addEventListener("input", () => {
          let strength = checkPasswordStrength(password.value);
          const passLen = password.value.length;
  
          // Set strength level
          let strengthTextContent = '';
          if (strength >= 4 && passLen >= 16) {
            strengthLevel.style.width = '100%';
            strengthTextContent = 'Strong';
            strengthLevel.style.backgroundColor = '#00b300';  // Green
          } else if (strength >= 4 && passLen >= 8 && passLen <= 12){
            strengthLevel.style.width = '70%';
            strengthTextContent = 'Moderate';
            strengthLevel.style.backgroundColor = '#ffbf00';  // Yellow
          } else if (strength >= 4 && passLen >= 8 && passLen > 12) {
            strengthLevel.style.width = '80%';
            strengthTextContent = 'Moderate';
            strengthLevel.style.backgroundColor = '#ffbf00';  // Yellow
          } else if (strength >= 3 && passLen >= 8 && passLen <= 12) {
            strengthLevel.style.width = '55%';
            strengthTextContent = 'Moderate';
            strengthLevel.style.backgroundColor = '#ffbf00';  // Yellow
          } else if (strength >= 3 && passLen < 8) {
            strengthLevel.style.width = '33%';
            strengthTextContent = 'Weak';
            strengthLevel.style.backgroundColor = '#ff4d4d';  // Red
          } else if (strength <= 2) {
            strengthLevel.style.width = '20%';
            strengthTextContent = 'Weak';
            strengthLevel.style.backgroundColor = '#ff4d4d';  // Red
          }
  
          // Update strength text
          strengthText.textContent = strengthTextContent;
        });
      }
  };
});

