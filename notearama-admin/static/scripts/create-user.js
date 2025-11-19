window.addEventListener("load", async () => {
  // Populate select fields.
  const statesByCountry = await getStates();

  const countries = document.getElementById("country");
  const states = document.getElementById("state");

  if (countries) {
    countries.addEventListener("change", () => {
      countries.blur();

      states.innerHTML = "";
      statesByCountry[countries.value]["states"].forEach((state, idx) => {
        const newOption = document.createElement('option');

        if (idx === 0) {
          newOption.classList.add("c-666");
        }
        newOption.classList.add("profile");
        newOption.value = state;
        newOption.textContent = state;

        states.appendChild(newOption);
      });

      states.removeAttribute("disabled");
    });

    countries.addEventListener("focusout", () => {
      countries.blur();
    });
  }

  if (states) {
    states.addEventListener("change", () => {
      states.blur();
    });
  }


  // Listen for clicks anywhere on the document
  document.addEventListener("click", function (event) {
    // Check if the click happened outside of the select element
    if (!countries.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      countries.blur();  // This will reset the background color
    }

    if (!states.contains(event.target)) {
      // Trigger the blur method manually to close the dropdown
      states.blur();  // This will reset the background color
    }
  });


  // ICONS
  const passShow = document.getElementById("pass-show-ico");
  const passHide = document.getElementById("pass-hide-ico");

  // BUTTONS
  const passHideShow = document.getElementById("show-pass");
  const submitCreateUser = document.getElementById("create-user-button");

  if (passHideShow) {
    passHideShow.addEventListener("click", (e) => {
      e.preventDefault();

      if (passwordInput.type === "password") {
        passwordInput.type = "text";
        passwordInput.style.setProperty('font-size', '16px', 'important');
        passShow.style.display = "none";
        passHide.style.display = "block";
      } else {
        passwordInput.type = "password";
        passwordInput.style.setProperty('font-size', '24px', 'important');
        passHide.style.display = "none";
        passShow.style.display = "block";
      }
    });
  }

  if (submitCreateUser) {
    submitCreateUser.addEventListener("click", async (e) => {
      e.preventDefault();

      resetErrors();
      const body = setRequestBody();
      console.log("BODY: ", body);
      if (body.isErrors) {
        // Render errors.
        setErrors(body);
      } else {
        // Submit
        submitCreateUser.innerHTML = `<div id="submit-loader" class="submit-loader-green">
        <div class="submit-spinner"><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div><div></div></div>
      </div>`;
        sendCreateUser(body);

        submitCreateUser.innerText = "Submit";
      }
    });
  }

  // INPUTS
  const roleInput = document.getElementById("role");
  const emailVerifiedInput = document.getElementById("email-verified");
  const emailInput = document.getElementById("email");
  const passwordInput = document.getElementById("password");
  const fnameInput = document.getElementById("first-name");
  const lnameInput = document.getElementById("last-name");
  const phoneInput = document.getElementById("phone");
  const mobileInput = document.getElementById("mobile");
  const cityInput = document.getElementById("city");


  // ERRORS
  const errRole = document.getElementById("err-role");
  const errVerify = document.getElementById("err-verify");
  const errEmail = document.getElementById("err-email");
  const errPassword = document.getElementById("err-password");
  const errFname = document.getElementById("err-fname");
  const errLname = document.getElementById("err-lname");
  const errPhone = document.getElementById("err-phone");
  const errMobile = document.getElementById("err-mobile");
  const errCountry = document.getElementById("err-country");
  const errState = document.getElementById("err-state");
  const errCity = document.getElementById("err-city");



  // FUNCTIONS

  const setRequestBody = () => {
    const errors = {};
    errors.isErrors = false;
    const body = {};

    console.log("COUNTRY: ", countries.value);
    console.log("STATES: ", states.value);

    // It should not possible to select an invalid value for role.
    const roleValue = parseInt(roleInput.value, 10);
    if (!roleValue) {
      errors.roleId = "role is required.";
    } else {
      body.role_id = roleValue;
    }

    // It should not possible to select an invalid value for email verified.
    const emailVerified = parseInt(emailVerifiedInput.value, 10);
    if (!emailVerified) {
      errors.emailVerified = "email verified is required.";
    } else {
      if (emailVerified === 1) {
        body.email_verified = false;
      } else if (emailVerified === 2) {
        body.email_verified = true;
      }
    }

    let isValidEmail = false;
    let isGmail = false;
    const emailValue = emailInput.value;
    if (!emailValue) {
      errors.email = "email is required.";
    } else {
      isValidEmail = evalEmailSubmit(emailValue);
      if (!isValidEmail) {
        errors.email = "email is invalid";
      } else {
        isGmail = emailIsGmail(emailValue);
        body.email = emailValue;
      }
    }

    const passwordValue = passwordInput.value;
    if (!passwordValue) {
      if (!isGmail) {
        errors.password = "password is required."
      }
    } else {
      const passwordErrors = validatePassword(passwordValue);
      if (passwordErrors.length > 0) {
        errors.password = passwordErrors[0];
      } else {
        body.password = passwordValue;
      }
    }

    const fnameValue = fnameInput.value;
    if (!fnameValue) {
      errors.firstName = "first name is required.";
    } else {
      if (fnameValue.length > 96) {
        errors.firstName = "first name must have a maximum of 96 characters.";
      } else {
        body.first_name = fnameValue;
      }
    }

    const lnameValue = lnameInput.value;
    if (!lnameValue) {
      errors.lastName = "last name is required.";
    } else {
      if (lnameValue.length > 96) {
        errors.lastName = "last name must have a maximum of 96 characters.";
      } else {
        body.last_name = lnameValue;
      }
    }

    const phoneValue = stripNonNumeric(phoneInput.value);
    if (phoneValue) {
      if (validatePhone(phoneValue)) {
        body.phone = phoneValue;
      } else {
        errors.phone = "phone number is invalid.";
      }
    }

    const mobileValue = stripNonNumeric(mobileInput.value);
    if (mobileValue) {
      if (validatePhone(mobileValue)) {
        body.mobile = mobileValue;
      } else {
        errors.mobile = "mobile number is invalid.";
      }
    } else {
      errors.mobile = "mobile number is required.";
    }

    if (!countries.value) {
      errors.country = "country is required.";
    } else if (countries.value === "-- Please select a country --") {
      errors.country = "country is required.";
    } else {
      body.country = countries.value;
    }


    if (!states.value) {
      errors.state = "state is required.";
    } else if (states.value === "-- Please select a state/region --") {
      errors.state = "state is required.";
    } else {
      body.state = state.value;
    }

    const cityValue = cityInput.value;
    if (!cityValue) {
      errors.city = "city is required.";
    } else {
      if (cityValue.length > 96) {
        errors.city = "city must have a maximum of 96 characters.";
      } else {
        body.city = cityValue;
      }
    }

    if (Object.entries(errors).length > 1) {
      errors.isErrors = true;
      return errors;
    } else {
      return body;
    }
  }

  const setErrors = (errors) => {
    if (errors.roleId) {
      errRole.innerText = errors.roleId;
    }
    if (errors.emailVerified) {
      errVerify.innerText = errors.emailVerified;
    }
    if (errors.email) {
      errEmail.innerText = errors.email;
    }
    if (errors.password) {
      errPassword.innerText = errors.password;
    }
    if (errors.firstName) {
      errFname.innerText = errors.firstName;
    }
    if (errors.lastName) {
      errLname.innerText = errors.lastName;
    }
    if (errors.phone) {
      errPhone.innerText = errors.phone;
    }
    if (errors.mobile) {
      errMobile.innerText = errors.mobile;
    }
    if (errors.country) {
      console.log("IN COUNTRY");
      errCountry.innerText = errors.country;
    }
    if (errors.state) {
      errState.innerText = errors.state;
    }
    if (errors.city) {
      errCity.innerText = errors.city;
    }
  }

  const resetErrors = () => {
    errRole.innerText = "";
    errVerify.innerText = "";
    errEmail.innerText = "";
    errPassword.innerText = "";
    errFname.innerText = "";
    errLname.innerText = "";
    errPhone.innerText = "";
    errMobile.innerText = "";
    errCountry.innerText = "";
    errState.innerText = "";
    errCity.innerText = "";
  }

  const sendCreateUser = async (body) => {
    const csrfToken = getCookie("seasurfarama");
    const res = await fetch("/users/create", {
      method: "POST",
      headers: { "Accept-Encoding": "gzip, br", "Content-Type": "application/json", "SEASURF": csrfToken, "X-Notearama-Fetch": "true" },
      body: JSON.stringify(body),
    });


    if (res.ok) {
      const json_res = await res.json();
      window.location = json_res.location;
    } else {
      const contentType = res.headers.get('Content-Type');
      if (contentType && contentType.includes('application/json')) {
        // If it's JSON, parse it
        let body = await res.json();
        setErrors(body);
      } else if (contentType && contentType.includes('text/')) {
        window.location = "/errors/500";
      }
    }
  }


});


const getStates = async () => {
  const res = await fetch("/static/json/countries-states-obj.min.json", {
    method: "GET",
    headers: { "Accept-Encoding": "gzip, br", "X-Notearama-Fetch": "true" },
  });

  if (res.ok) {
    const jsonObj = await res.json();
    return jsonObj;
  }
}

const evalEmailSubmit = (userInput) => {
  if (userInput.length === 0) return false;

  // Indexes
  let i = 0;
  let charCount = 0;
  let atIdx;
  let periodIdx;

  // Booleans
  let hasAt = false;

  // Iterate until @ symbol if it exists
  for (; i < userInput.length; i++) {
    // Ensure a valid first character for the local portion.
    if (i === 0 && validFirstChar(userInput[i])) {
      return false;
    }

    // Ensure no period immediately precedes the @
    if (userInput[i] === '.') {
      if (userInput[i+1] === '@') {
        return false;
      }
    }

    // Ensure there is no period immediately after the @
    if (userInput[i] === '@') {
      if (userInput[i+1] === '.') {
        return false;
      }
      hasAt = true;
      atIdx = i;
      i++;
      break;
    }

    charCount++;
  }

  // Check if @ is present.
  if (!hasAt) {
    // If no @
    return false;
  }

  // Validate local portion of email
  if (!validLocal(userInput.slice(0, i-1))) { // Subtract 1 as to not include the @
    return false;
  }

  charCount = 0;

  for (; i < userInput.length; i++) {
    if (userInput[i] === '.') {
      periodIdx = i;
      i++;
      break;
    }
    charCount++;
  }

  if (periodIdx === undefined) {
    return false;
  } else {
    if (!userInput[i]) {
      return false;
    }
  }

  if (userInput.length > 320) return "Email address must be less than or equal to 320 characters in length";

  return true;
}

const emailIsGmail = (email) => {
  return /gmail\.com/.test(email);
}

const validatePassword = (input) => {
  const passwordErrors = [];

  // const hasCapitol = /[A-Z]/.test(input);
  // Test for capital letter(s).
  if (!/[A-Z]/.test(input)) {
    passwordErrors.push("password requires a capital letter.");
  }

  // const hasLowercase = /[a-z]/.test(input);
  // Test for lowercase letter(s).
  if (!/[a-z]/.test(input)) {
    passwordErrors.push("password requires a lowercase letter.");
  }

  // Test for special character(s).
  if  (!/[!@#$%^&*(),.?":{}|<>]/.test(input)) {
    passwordErrors.push("password requires a special symbol.");
  }

  // Test for number(s).
  if (!/\d/.test(input)) {
    passwordErrors.push("password requires a number.");
  }

  // Test for minimum length.
  if (input.length < 14) {
    passwordErrors.push("password must have a minimum length of 14 characters.");
  }

  return passwordErrors;
}


function stripNonNumeric(input) {
  if (!input) {
    return "";
  }
  // Replace all non-numeric characters with an empty string
  return input.replace(/\D/g, '');
}

function validatePhone(input) {
    if (!input) {
      return false;
    }

    // Check if length is greater than 15
    if (input.length > 15) {
        return false;
    }

    // Check if the string contains only numeric characters using regex
    const regex = /^[0-9]+$/;
    return regex.test(input);
}

const validFirstChar = (c) => {
  return /^[\.!@#$%&'\)\(\*\+,:;=><?\^]+$/.test(c);
}

const validLocal = (val) => {
  return /^[a-zA-Z0-9._-]+$/.test(val);
}

function getCookie(name) {
  const value = `; ${document.cookie}`;
  const parts = value.split(`; ${name}=`);
  if (parts.length === 2) return parts.pop().split(';').shift();
  return null;  // Return null if the cookie is not found
}